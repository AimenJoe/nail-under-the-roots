//! 볕과 자람(잊힌 정원, 0415)의 월드 쪽: 가림막을 치면 접히고 펴지고, 덩굴은 볕·그늘대로 자라고 시든다(규칙 `vines.rs`).
//! 덩굴이 서거나 누워 막는 칸이 바뀌면 막는 자리를 다시 짓고(`wild_walls`), 새로 막힌 칸 위의 몸은 가까운 땅으로 민다
//! (`systems.md` S5 "위에 선 것은 가까운 땅으로").
//! 세 곳의 풀(`trail`, 0417): 돌담 어귀에 처음 서면 G-1(`GardenArrive`), 무더기의 씨앗은 닿으면 줍고(`sow_tick`), 꼬리표 자리에서
//! 버튼으로 심는다(`plant`). 셋 다 심으면 돌담 틈의 덩굴씨가 깨고, 다 서면 `Fact::Sown`(`trail` 끝).
//! 뜰 셋(`yards`, 0418): 볕 드는 뜰마다 덩굴 너머의 잠든 화단에 닿으면 핀다(`yard_tick` → `GardenYard`), 끝난 뜰 몫만큼
//! 참나무의 덩굴 고리가 걷힌다(`oak_rings`). 참나무 밑동은 `oak_here`.

use super::*;
use crate::map::cell_center;

/// 자라난 덩굴 잎 부스러기·시든 덩굴의 마른 짚.
const LEAF: Color = Color::new(0.62, 0.86, 0.38, 1.0);
const STRAW: Color = Color::new(0.86, 0.76, 0.46, 1.0);
/// 심을 때 튀는 흙.
const SOIL: Color = Color::new(0.50, 0.36, 0.22, 1.0);
/// 화단이 필 때 흩날리는 꽃잎.
const PETAL: Color = Color::new(1.0, 0.82, 0.42, 1.0);

impl World {
    /// 한 틱: 자라고 시들고, 막는 칸이 바뀌면 그 칸 위의 것을 민다.
    pub(super) fn vine_tick(&mut self, dt: f32) {
        let Some(v) = self.vines.as_mut() else {
            return;
        };
        let step = v.tick(dt);
        if step.rose.is_empty() && step.fell.is_empty() {
            return;
        }
        // 돌담 틈의 덩굴이 다 섰다: 담을 넘는 길(`trail` 끝 — 하는 중일 때 한 번).
        if v.gap_open()
            && step.rose.iter().any(|&i| v.vines[i].gap)
            && self.adv.lore.stage("trail") == crate::ventures::Stage::Doing
        {
            self.adv.events.push(crate::adventure::AdvEvent::Venture(
                crate::ventures::Fact::Sown,
            ));
        }
        // 새로 막는 칸: 선 벽 · 누운 길(도랑).
        let closed: Vec<Vec2> = step
            .rose
            .iter()
            .filter(|&&i| v.vines[i].wall)
            .chain(step.fell.iter().filter(|&&i| !v.vines[i].wall))
            .map(|&i| v.vines[i].at)
            .collect();
        let rose: Vec<Vec2> = step.rose.iter().map(|&i| v.vines[i].at).collect();
        let fell: Vec<Vec2> = step.fell.iter().map(|&i| v.vines[i].at).collect();
        self.wild_walls();
        for at in &rose {
            clods(&mut self.juice.fx, *at, 2, LEAF, 40.0);
        }
        for at in &fell {
            clods(&mut self.juice.fx, *at, 2, STRAW, 30.0);
        }
        if !rose.is_empty() {
            self.juice.audio.play(sfx::Id::Step);
        }
        if !fell.is_empty() {
            self.juice.audio.play(sfx::Id::Snip);
        }
        if closed.is_empty() {
            return;
        }
        let on = |p: Vec2| closed.iter().any(|c| (p - *c).abs().max_element() < 8.0);
        if on(self.player.pos) {
            if let Some(to) = self.dry_near(self.player.pos) {
                self.player.pos = to;
                self.player.prev_pos = to;
            }
        }
        let outs: Vec<(usize, Vec2)> = self
            .enemies
            .iter()
            .enumerate()
            .filter(|(_, e)| e.alive && on(e.pos))
            .filter_map(|(k, e)| self.dry_near(e.pos).map(|to| (k, to)))
            .collect();
        for (k, to) in outs {
            self.enemies[k].pos = to;
        }
        if let Some(p) = self.companion.as_ref().map(|c| c.pos).filter(|p| on(*p)) {
            if let (Some(to), Some(c)) = (self.dry_near(p), self.companion.as_mut()) {
                c.pos = to;
            }
        }
        if let Some(p) = self.npc.as_ref().map(|n| n.pos).filter(|p| on(*p)) {
            if let (Some(to), Some(n)) = (self.dry_near(p), self.npc.as_mut()) {
                n.pos = to;
            }
        }
    }

    /// 덩굴 덫(0422): 선 덫에 걸어 닿으면 감긴다 — 덫 쪽으로 끌려가 `SNARE_LOCK` 동안 서서 손을 못 쓴다(흰 실 매듭이 줄인다,
    /// 특기로는 끊고 나온다). 감은 덫은 `SNARE_REARM` 동안 늘어져 그 사이 걸어 나간다. 땅속·뛰기는 지나간다.
    pub(super) fn snare_tick(&mut self) {
        if !self.player.on_foot() || !self.player.is_alive() {
            return;
        }
        let pp = self.player.pos;
        let rr = self.player.radius() + t::SNARE_R;
        let Some(s) = self.vines.as_mut().and_then(|v| {
            v.snares
                .iter_mut()
                .find(|s| s.armed() && s.at.distance_squared(pp) <= rr * rr)
        }) else {
            return;
        };
        s.rearm = t::SNARE_REARM;
        let at = s.at;
        let lock = t::SNARE_LOCK * self.player.stats.wrap_mul;
        let to = pp.lerp(at, t::SNARE_PULL);
        if !self.room.is_solid(to, self.player.radius()) {
            self.player.pos = to;
        }
        self.player.recoil(at, 0.0, lock);
        self.player.state = crate::player::State::Recover { time: lock };
        self.juice.audio.play(sfx::Id::Snip);
        self.juice.feel.add_trauma(crate::tuning::SNARE_TRAUMA);
        self.juice.fx.push(ring(pp, 4.0, 14.0, 0.25, LEAF));
        clods(&mut self.juice.fx, at, 4, LEAF, 50.0);
    }

    /// 타 하나가 가림막에 닿으면 접거나 편다 — 한 스윙은 한 가림막을 한 번. 탄(도토의 씨앗)도 친다.
    pub(crate) fn hit_screens(&mut self, s: &Strike) {
        let Some(v) = self.vines.as_mut() else {
            return;
        };
        let mut hit = Vec::new();
        for i in 0..v.screens.len() {
            let at = v.screens[i].at;
            if s.shape.overlaps_circle(at, t::SCREEN_R) && v.hit(i, s.sp_key()) {
                hit.push(at);
            }
        }
        for at in hit {
            self.juice.audio.play(sfx::Id::Dodge);
            clods(&mut self.juice.fx, at + vec2(0.0, -6.0), 3, STRAW, 40.0);
        }
    }

    /// 정원의 씨앗을 기록에 맞춘다(`apply_facts`): 정원 지도에서만, `trail`이 끝났으면 다 심은 채 · 돌담 틈은 다 자란 채.
    pub(super) fn sync_sowing(&mut self) {
        if self.adv.region != Some(crate::wild::GARDEN) {
            self.sowing = None;
            return;
        }
        if self.adv.lore.stage("trail") == crate::ventures::Stage::Done {
            self.sowing = Some(crate::vines::Sowing::sown());
            if self.vines.as_mut().is_some_and(|v| v.wake_gap(true)) {
                self.wild_walls();
            }
        } else if self.sowing.is_none() {
            self.sowing = Some(crate::vines::Sowing::new());
        }
    }

    /// 잊힌 정원(G-1, 0417): 수관을 다 풀었고 `trail`은 아직인데 돌담 어귀(담 서쪽)에 둘레를 볼 틈만큼 서 있으면 `GardenArrive` 한 번.
    pub(super) fn garden_tick(&mut self) {
        use crate::ventures::Stage;
        if self.garden_told
            || self.adv.region != Some(crate::wild::GARDEN)
            || self.adv.place != Place::Wild
            || self.adv.fade.is_some()
        {
            return;
        }
        let l = &self.adv.lore;
        let outside = self.gap_x().is_some_and(|x| self.player.pos.x < x);
        if l.stage("trail") == Stage::NotYet
            && l.stage("lift") == Stage::Done
            && outside
            && self.time - self.here_since > t::CANOPY_ARRIVE_WAIT
        {
            self.garden_told = true;
            self.adv
                .events
                .push(crate::adventure::AdvEvent::GardenArrive);
        }
    }

    /// 돌담 틈의 서쪽 끝(px) — 담 밖(어귀)인가를 가른다.
    fn gap_x(&self) -> Option<f32> {
        let v = self.vines.as_ref()?;
        v.vines
            .iter()
            .filter(|vi| vi.gap)
            .map(|vi| vi.at.x - 8.0)
            .reduce(f32::min)
    }

    /// 돌담 틈의 한가운데(장면의 카메라).
    pub fn trail_gap(&self) -> Option<Vec2> {
        let v = self.vines.as_ref()?;
        let gap: Vec<Vec2> = v.vines.iter().filter(|vi| vi.gap).map(|vi| vi.at).collect();
        (!gap.is_empty()).then(|| gap.iter().sum::<Vec2>() / gap.len() as f32)
    }

    /// `trail`을 하는 중인가(씨앗을 줍고 심는 때).
    fn sowing_now(&self) -> bool {
        self.adv.region == Some(crate::wild::GARDEN)
            && self.adv.lore.stage("trail") == crate::ventures::Stage::Doing
    }

    /// 무더기 한가운데 놓인 씨앗(`Sprig` 차례): 그 자리와 아직 놓여 있나.
    pub fn trail_seeds(&self) -> Vec<(Vec2, crate::vines::Seed)> {
        let Some(s) = self.sowing.as_ref() else {
            return Vec::new();
        };
        crate::vines::TRAIL_SEEDS
            .iter()
            .zip(s.seeds)
            .map(|(&(x, y), st)| (cell_center(x, y), st))
            .collect()
    }

    /// 꼬리표가 꽂힌 심는 자리(`Sprig` 차례).
    pub fn trail_beds(&self) -> Vec<(Vec2, crate::vines::Seed)> {
        let Some(s) = self.sowing.as_ref() else {
            return Vec::new();
        };
        crate::vines::TRAIL_BEDS
            .iter()
            .zip(s.seeds)
            .map(|(&(x, y), st)| (cell_center(x, y), st))
            .collect()
    }

    /// 무더기의 씨앗에 닿으면 줍는다(`trail` 하는 중).
    pub(super) fn sow_tick(&mut self) {
        if !self.sowing_now() || !self.player.is_alive() {
            return;
        }
        let p = self.player.pos;
        let took: Vec<(usize, Vec2)> = self
            .trail_seeds()
            .into_iter()
            .enumerate()
            .filter(|(_, (q, st))| {
                *st == crate::vines::Seed::Lying && q.distance(p) < t::SOW_PICK_R
            })
            .map(|(i, (q, _))| (i, q))
            .collect();
        for (i, q) in took {
            if self.sowing.as_mut().is_some_and(|s| s.take(i)) {
                self.juice.audio.play(sfx::Id::Pickup);
                self.juice
                    .fx
                    .push(super::fx::glint(q + vec2(0.0, -4.0), LEAF, 0.5));
            }
        }
    }

    /// 들고 있는 씨앗을 심을 꼬리표 자리 곁이면 그 번호(말풍선·버튼 `Interact::Plant`).
    pub fn bed_near(&self) -> Option<usize> {
        if !self.sowing_now() {
            return None;
        }
        let p = self.player.pos;
        self.trail_beds()
            .into_iter()
            .enumerate()
            .filter(|(_, (q, st))| {
                *st == crate::vines::Seed::Carried && q.distance(p) < t::INTERACT_RADIUS
            })
            .min_by(|a, b| a.1 .0.distance(p).total_cmp(&b.1 .0.distance(p)))
            .map(|(i, _)| i)
    }

    /// 꼬리표 자리 `i`에 심는다: 흙이 튀고, 셋째면 돌담 틈의 덩굴씨가 깬다(볕에서 `VINE_GROW` 뒤 길 — 다 서면 `Fact::Sown`).
    pub fn plant(&mut self, i: usize) {
        if !self.sowing_now() || !self.sowing.as_mut().is_some_and(|s| s.plant(i)) {
            return;
        }
        let Some(&(x, y)) = crate::vines::TRAIL_BEDS.get(i) else {
            return;
        };
        let at = cell_center(x, y);
        self.juice.audio.play(sfx::Id::Burrow);
        clods(&mut self.juice.fx, at, 4, SOIL, 40.0);
        if self.sowing.as_ref().is_some_and(|s| s.done()) {
            if let Some(v) = self.vines.as_mut() {
                v.wake_gap(false);
            }
            self.juice.audio.play(sfx::Id::Unbind);
        }
    }

    /// 생태 조사(0428)를 하는 때인가: 정원에서, 건네받은 자리(`handover`)가 끝난 뒤.
    fn survey_now(&self) -> bool {
        self.adv.region == Some(crate::wild::GARDEN)
            && self.adv.lore.stage("handover") == crate::ventures::Stage::Done
    }

    /// 엉킨 풀 포기(지도 글자 차례): 자리 · 온 곳 · 제자리에 꽂았나. 조사 때가 아니면 없다.
    pub fn survey_plants(&self) -> Vec<(Vec2, crate::vines::Sprig, bool)> {
        if !self.survey_now() {
            return Vec::new();
        }
        let done = self.adv.lore.survey();
        self.errand_marks(crate::errands::SURVEY_MARK)
            .into_iter()
            .zip(crate::errands::SURVEY_KINDS)
            .enumerate()
            .map(|(i, (at, k))| (at, k, done & (1 << i) != 0))
            .collect()
    }

    /// 생태 조사의 한 틱(`errand_tick`의 정원 갈래): 처음 엉킨 풀 곁에 서면 알린다.
    pub(super) fn survey_tick(&mut self) {
        if self.adv.lore.survey_asked() {
            return;
        }
        let p = self.player.pos;
        if self
            .survey_plants()
            .iter()
            .any(|(at, _, _)| at.distance(p) < t::SURVEY_NOTICE_R)
            && !self.told(crate::adventure::AdvEvent::SurveyOpen)
        {
            self.adv.events.push(crate::adventure::AdvEvent::SurveyOpen);
        }
    }

    /// 빈손으로 꺾을 포기 곁이면 그 번호(말풍선·버튼 `Interact::Pluck`) — 포포가 말을 꺼낸 뒤, 아직 제자리가 아닌 것.
    /// 엉킨 풀 사이를 지나가다 저절로 꺾지 않게 버튼으로(포기가 촘촘해 닿기만으로는 스쳐 지나갔다 — 화면 확인).
    pub fn pluck_near(&self) -> Option<usize> {
        if self.survey_hold.is_some() || !self.adv.lore.survey_asked() {
            return None;
        }
        let p = self.player.pos;
        self.survey_plants()
            .into_iter()
            .enumerate()
            .filter(|(_, (at, _, done))| !*done && at.distance(p) < t::INTERACT_RADIUS)
            .min_by(|a, b| a.1 .0.distance(p).total_cmp(&b.1 .0.distance(p)))
            .map(|(i, _)| i)
    }

    /// 포기 `i`를 꺾어 든다(머리 위에).
    pub fn pluck(&mut self, i: usize) {
        if self.pluck_near() != Some(i) {
            return;
        }
        let Some(&(at, _, _)) = self.survey_plants().get(i) else {
            return;
        };
        self.survey_hold = Some(i);
        self.juice.audio.play(sfx::Id::Snip);
        clods(&mut self.juice.fx, at, 2, LEAF, 30.0);
    }

    /// 든 포기를 꽂아 볼 꼬리표 자리 곁이면 그 번호(`Sprig` 차례 — 말풍선·버튼 `Interact::Graft`). 어느 꼬리표든 뜬다.
    pub fn graft_near(&self) -> Option<usize> {
        if self.survey_hold.is_none() || !self.survey_now() {
            return None;
        }
        let p = self.player.pos;
        crate::vines::TRAIL_BEDS
            .iter()
            .map(|&(x, y)| cell_center(x, y))
            .enumerate()
            .filter(|(_, q)| q.distance(p) < t::INTERACT_RADIUS)
            .min_by(|a, b| a.1.distance(p).total_cmp(&b.1.distance(p)))
            .map(|(i, _)| i)
    }

    /// 든 포기를 꼬리표 자리 `bed`에 꽂아 본다: (포기 번호, 맞았나). 맞으면 손이 비고 흙이 튄다 — 기록은 앱이
    /// (`errands::sort_plant`). 틀리면 든 채로.
    pub fn graft(&mut self, bed: usize) -> Option<(usize, bool)> {
        let i = self.survey_hold?;
        if !self.survey_now() {
            return None;
        }
        let &(x, y) = crate::vines::TRAIL_BEDS.get(bed)?;
        let kind = *crate::errands::SURVEY_KINDS.get(i)?;
        let right = crate::vines::Sprig::ALL.get(bed) == Some(&kind);
        let at = cell_center(x, y);
        if right {
            self.survey_hold = None;
            self.juice.audio.play(sfx::Id::Burrow);
            clods(&mut self.juice.fx, at, 3, SOIL, 30.0);
            self.juice
                .fx
                .push(super::fx::glint(at + vec2(0.0, -6.0), LEAF, 0.5));
        } else {
            self.juice.audio.play(sfx::Id::Deny);
        }
        Some((i, right))
    }

    /// 참나무 밑동 자리(정원 지도의 `O`, 0418) — 그림의 발밑.
    pub fn oak_here(&self) -> Option<Vec2> {
        (self.adv.region == Some(crate::wild::GARDEN))
            .then(|| {
                crate::wild::cells_of(
                    crate::wild::REGIONS[crate::wild::GARDEN].rows,
                    crate::vines::OAK_MARK,
                )
                .first()
                .copied()
            })
            .flatten()
    }

    /// 뜰 셋의 지금 비트: 기록 + 이 월드에서 막 알린 것.
    pub fn yard_bits(&self) -> u8 {
        self.adv.lore.yard_bits() | self.yard_seen
    }

    /// 참나무에 남은 덩굴 고리(뜰 몫이 끝날 때마다 한 겹, `yards`가 끝나면 없다).
    pub fn oak_rings(&self) -> u8 {
        if self.adv.lore.stage("yards") == crate::ventures::Stage::Done {
            return 0;
        }
        crate::vines::oak_rings(self.yard_bits())
    }

    /// 볕 드는 뜰의 화단 셋(자리, 깨웠나) — 정원에서만.
    pub fn sun_beds(&self) -> Vec<(Vec2, bool)> {
        if self.adv.region != Some(crate::wild::GARDEN) {
            return Vec::new();
        }
        let bits = self.yard_bits();
        let all = self.adv.lore.stage("yards") == crate::ventures::Stage::Done;
        crate::vines::SUN_BEDS
            .iter()
            .enumerate()
            .map(|(i, &(x, y))| {
                let bit = crate::vines::SUN_BED_BIT + i as u8;
                (cell_center(x, y), all || bits & 1 << bit != 0)
            })
            .collect()
    }

    fn in_yard_region(&self, region: usize) -> bool {
        self.adv.region == Some(region) && self.adv.place == Place::Wild
    }

    fn yards_in(&self, region: usize) -> bool {
        self.in_yard_region(region) && self.adv.lore.stage("yards") == crate::ventures::Stage::Doing
    }

    fn yards_active_in(&self, region: usize) -> bool {
        self.adv.fade.is_none() && self.yards_in(region)
    }

    /// 뜰 몫을 이미 끝냈나: 저장된 기록과 이 월드에서 막 알린 비트를 함께 본다.
    fn yard_done(&self, bit: u8) -> bool {
        self.adv.lore.stage("yards") == crate::ventures::Stage::Done
            || self.yard_bits() & (1 << bit) != 0
    }

    /// 앱이 저장하기 전에도 같은 몫을 한 번만 알린다.
    fn report_yard_completion(&mut self, bit: u8) {
        if !self.yard_done(bit) {
            self.yard_seen |= 1 << bit;
            self.adv
                .events
                .push(crate::adventure::AdvEvent::GardenYard(bit));
        }
    }

    /// 볕 드는 뜰의 잠든 화단에 닿으면 핀다(`yards` 하는 중): 꽃잎이 흩날리고, 앱이 기록한다.
    pub(super) fn yard_tick(&mut self) {
        if !self.yards_active_in(crate::wild::GARDEN) || !self.player.is_alive() {
            return;
        }
        let p = self.player.pos;
        let Some((i, (at, _))) = self
            .sun_beds()
            .into_iter()
            .enumerate()
            .find(|(_, (at, done))| !done && at.distance(p) < t::YARD_BED_R)
        else {
            return;
        };
        self.juice.audio.play(sfx::Id::Unbind);
        clods(&mut self.juice.fx, at, 6, PETAL, 36.0);
        clods(&mut self.juice.fx, at, 4, LEAF, 28.0);
        self.report_yard_completion(crate::vines::SUN_BED_BIT + i as u8);
    }

    /// 정원 잔디의 씨앗 굴 어귀(흙 둔덕 구멍, 0419) — 정원에서만.
    pub fn cellar_mouth(&self) -> Option<Vec2> {
        self.in_yard_region(crate::wild::GARDEN)
            .then(|| {
                crate::wild::cells_of(
                    crate::wild::REGIONS[crate::wild::GARDEN].rows,
                    crate::vines::CELLAR_MOUTH,
                )
                .first()
                .copied()
            })
            .flatten()
    }

    fn in_cellar(&self) -> bool {
        self.in_yard_region(crate::wild::SEED_CELLAR)
    }

    fn cellar_cells(&self, mark: char) -> Vec<Vec2> {
        crate::wild::cells_of(crate::wild::REGIONS[crate::wild::SEED_CELLAR].rows, mark)
    }

    /// 씨앗 굴의 꼬리표 셋(자리, 찾았나) — 굴 몫이 끝나기 전, 굴 안에서만. 차례가 `Sprig` 차례(그림).
    pub fn cellar_tags(&self) -> Vec<(Vec2, bool)> {
        if !self.in_cellar() || self.yard_done(crate::vines::YARD_SEED) {
            return Vec::new();
        }
        self.cellar_cells(crate::vines::CELLAR_TAG)
            .into_iter()
            .enumerate()
            .map(|(i, q)| (q, self.cellar_found & 1 << i != 0))
            .collect()
    }

    /// 문 덩굴이 아직 막고 있나(꼬리표 셋을 다 찾기 전).
    pub fn cellar_gate_shut(&self) -> bool {
        self.cellar_tags().iter().any(|(_, found)| !found)
    }

    /// 문 덩굴 칸(굴 안에서만 — 걷힌 뒤에도 자리는 남는다).
    pub fn cellar_gate(&self) -> Vec<Vec2> {
        if !self.in_cellar() {
            return Vec::new();
        }
        self.cellar_cells(crate::vines::CELLAR_GATE)
    }

    /// 씨앗 항아리 줄의 자리(굴 안에서만).
    pub fn cellar_shelf(&self) -> Option<Vec2> {
        if !self.in_cellar() {
            return None;
        }
        self.cellar_cells(crate::vines::CELLAR_SHELF)
            .first()
            .copied()
    }

    /// 씨앗 굴(0419, `yards` 하는 중): 꼬리표에 닿으면 줍고(이 월드에서만), 셋 다면 문 덩굴이 걷히고, 항아리 줄 앞에 서면
    /// 씨앗 굴 몫을 알린다(앱이 기록하고 G-2 한마디).
    pub(super) fn cellar_tick(&mut self) {
        let bit = crate::vines::YARD_SEED;
        if !self.yards_active_in(crate::wild::SEED_CELLAR)
            || !self.player.is_alive()
            || self.yard_done(bit)
        {
            return;
        }
        let p = self.player.pos;
        let mut tags = self.cellar_tags();
        let was_shut = tags.iter().any(|(_, found)| !found);
        if let Some((i, (at, found))) = tags
            .iter_mut()
            .enumerate()
            .find(|(_, (at, found))| !*found && at.distance(p) < t::CELLAR_TAG_R)
        {
            self.cellar_found |= 1 << i;
            *found = true;
            self.juice.audio.play(sfx::Id::Pickup);
            clods(&mut self.juice.fx, *at, 4, STRAW, 24.0);
        }
        let shut = tags.iter().any(|(_, found)| !found);
        if was_shut && !shut {
            // 셋 다: 문 덩굴이 시들어 걷힌다.
            self.juice.audio.play(sfx::Id::Unbind);
            for c in self.cellar_gate() {
                clods(&mut self.juice.fx, c, 3, LEAF, 30.0);
            }
            self.wild_walls();
        }
        if !shut
            && self
                .cellar_shelf()
                .is_some_and(|q| q.distance(p) < t::CELLAR_SHELF_R)
        {
            self.report_yard_completion(bit);
        }
    }

    fn in_ditch(&self) -> bool {
        self.in_yard_region(crate::wild::DITCH)
    }

    /// 물 대는 도랑의 갈래 셋 — 처음에 빠져 있던 묶음 번호(도랑에서만).
    pub fn ditch_branches(&self) -> Vec<usize> {
        let Some(s) = self.sluices.as_ref().filter(|_| self.in_ditch()) else {
            return Vec::new();
        };
        let dry = crate::wild::cells_of(
            crate::wild::REGIONS[crate::wild::DITCH].rows,
            crate::wild::BASIN_DRY,
        );
        (0..s.basins.len())
            .filter(|&i| s.basins[i].cells.iter().any(|c| dry.contains(c)))
            .collect()
    }

    /// 도랑 몫이 끝난 기록이면 갈래 셋은 처음부터 물이 찬 채(`apply_facts`).
    pub(super) fn sync_ditch(&mut self) {
        if !self.in_ditch() || !self.yard_done(crate::vines::YARD_DITCH) {
            return;
        }
        let branches = self.ditch_branches();
        if let Some(s) = self.sluices.as_mut() {
            for i in branches {
                s.basins[i].full = true;
                s.basins[i].turn = None;
            }
        }
        self.wild_walls();
    }

    /// 물 대는 도랑(0420, `yards` 하는 중): 갈래 셋에 물이 다 차 오르면 도랑 몫을 알린다(앱이 기록하고 G-2 한마디).
    pub(super) fn ditch_tick(&mut self) {
        let bit = crate::vines::YARD_DITCH;
        if !self.yards_active_in(crate::wild::DITCH) || self.yard_done(bit) {
            return;
        }
        let branches = self.ditch_branches();
        let Some(s) = self.sluices.as_ref() else {
            return;
        };
        if !crate::vines::ditches_watered(s, &branches) {
            return;
        }
        let ends: Vec<Vec2> = branches
            .iter()
            .filter_map(|&i| s.basins[i].cells.last().copied())
            .collect();
        self.juice.audio.play(sfx::Id::Unbind);
        for at in ends {
            clods(&mut self.juice.fx, at, 4, LEAF, 30.0);
        }
        self.report_yard_completion(bit);
    }

    /// 포포가 앞서 가는 볼거리(`trail` 하는 중): 아직 놓인 씨앗, 들고 있는 씨앗의 꼬리표 자리.
    pub(super) fn sowing_sights(&self) -> Vec<Vec2> {
        // 물 대는 도랑: 큰 물길이 막고 있으면 그 물목, 아니면 아직 빈 갈래의 물목.
        if self.in_ditch() && !self.yard_done(crate::vines::YARD_DITCH) {
            let branches = self.ditch_branches();
            if let Some(s) = self.sluices.as_ref() {
                let main_full =
                    (0..s.basins.len()).any(|i| !branches.contains(&i) && s.basins[i].full);
                return s
                    .latches
                    .iter()
                    .filter(|l| {
                        let branch = branches.contains(&l.basin);
                        if main_full {
                            !branch
                        } else {
                            branch && !s.basins[l.basin].full
                        }
                    })
                    .map(|l| l.at)
                    .collect();
            }
        }
        // 씨앗 굴: 아직 못 찾은 꼬리표, 다 찾았으면 항아리 줄.
        let tags = self.cellar_tags();
        if !tags.is_empty() {
            let left: Vec<Vec2> = tags.iter().filter(|(_, f)| !f).map(|(q, _)| *q).collect();
            if left.is_empty() {
                return self.cellar_shelf().into_iter().collect();
            }
            return left;
        }
        if self.yards_in(crate::wild::GARDEN) {
            return self
                .sun_beds()
                .into_iter()
                .filter(|(_, done)| !done)
                .map(|(q, _)| q)
                .collect();
        }
        if !self.sowing_now() {
            return Vec::new();
        }
        use crate::vines::Seed;
        self.trail_seeds()
            .into_iter()
            .filter(|(_, st)| *st == Seed::Lying)
            .chain(
                self.trail_beds()
                    .into_iter()
                    .filter(|(_, st)| *st == Seed::Carried),
            )
            .map(|(q, _)| q)
            .collect()
    }

    /// 막는 자리(`wild_walls`): 막는 덩굴 칸 + 가림막의 두 기둥 발.
    pub(super) fn vine_walls(&self) -> Vec<Rect> {
        let Some(v) = self.vines.as_ref() else {
            return Vec::new();
        };
        let (hx, hy) = t::SCREEN_HALF;
        v.blocking()
            .map(|c| Rect::new(c.x - 8.0, c.y - 8.0, 16.0, 16.0))
            .chain(
                v.screens
                    .iter()
                    .map(|s| Rect::new(s.at.x - hx, s.at.y + 4.0 - hy, hx * 2.0, hy * 2.0)),
            )
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(w: &mut World, secs: f32) {
        for _ in 0..(secs * 60.0) as usize {
            w.vine_tick(1.0 / 60.0);
        }
    }

    /// 뜰 셋(0418): 볕 드는 뜰의 화단에 닿으면 한 번 알리고, 셋을 다 적으면 고리가 한 겹 걷힌다.
    #[test]
    fn waking_the_sun_beds_peels_one_ring_off_the_oak() {
        use crate::adventure::AdvEvent;
        use crate::lore::Lore;
        use crate::ventures;
        let mut p = crate::profile::Profile::default();
        for id in ["lift", "trail"] {
            let v = ventures::get(id).unwrap();
            ventures::start(&mut p, v);
            ventures::finish(&mut p, v);
        }
        ventures::start(&mut p, ventures::get("yards").unwrap());
        let mut w = World::wild(crate::wild::GARDEN, Some('2'));
        w.adv.lore = Lore::of(&p);
        w.apply_facts();
        let oak = w.oak_here().expect("참나무");
        assert!(w.room.is_solid(oak + vec2(0.0, 4.0), 3.0), "밑동은 막는다");
        assert!(
            !w.room.is_solid(oak + vec2(0.0, -24.0), 3.0),
            "가지 밑은 지나간다"
        );
        assert_eq!(w.oak_rings(), 3);
        let beds: Vec<Vec2> = w.sun_beds().iter().map(|b| b.0).collect();
        for (i, q) in beds.iter().enumerate() {
            w.player.pos = *q;
            w.yard_tick();
            w.yard_tick();
            let bit = crate::vines::SUN_BED_BIT + i as u8;
            let n = w
                .adv
                .events
                .iter()
                .filter(|e| **e == AdvEvent::GardenYard(bit))
                .count();
            assert_eq!(n, 1, "화단 {i}은 한 번");
            assert!(crate::lore::record_yard(&mut p, bit));
        }
        w.adv.lore = Lore::of(&p);
        assert_ne!(w.yard_bits() & 1 << crate::vines::YARD_SUN, 0);
        assert_eq!(w.oak_rings(), 2);
        assert_eq!(ventures::stage(&p, "yards"), ventures::Stage::Doing);
        assert!(crate::lore::record_yard(&mut p, crate::vines::YARD_SEED));
        assert!(crate::lore::record_yard(&mut p, crate::vines::YARD_DITCH));
        assert_eq!(ventures::stage(&p, "yards"), ventures::Stage::Done);
        w.adv.lore = Lore::of(&p);
        assert_eq!(w.oak_rings(), 0);
    }

    #[test]
    fn ticking_a_garden_reentry_only_reports_the_unrecorded_bed() {
        use crate::adventure::AdvEvent;
        use crate::lore::Lore;
        use crate::ventures;
        use crate::vines::SUN_BED_BIT;

        let mut p = crate::profile::Profile::default();
        for id in ["lift", "trail"] {
            let v = ventures::get(id).unwrap();
            ventures::start(&mut p, v);
            ventures::finish(&mut p, v);
        }
        ventures::start(&mut p, ventures::get("yards").unwrap());
        assert!(crate::lore::record_yard(&mut p, SUN_BED_BIT));

        let mut w = World::wild(crate::wild::GARDEN, Some('2'));
        w.adv.lore = Lore::of(&p);
        w.apply_facts();
        let beds = w.sun_beds();
        assert!(beds[0].1);
        assert!(!beds[1].1);

        let idle = Actions::default();
        w.player.pos = beds[0].0;
        w.tick(&idle);
        w.player.pos = beds[1].0;
        w.tick(&idle);
        w.tick(&idle);

        let reported: Vec<_> = w
            .adv
            .events
            .iter()
            .filter_map(|e| match e {
                AdvEvent::GardenYard(bit) => Some(*bit),
                _ => None,
            })
            .collect();
        assert_eq!(reported, [SUN_BED_BIT + 1]);
    }

    /// 씨앗 굴(0419): 둔덕 구멍으로 내려가고, 꼬리표 셋을 주우면 문 덩굴이 걷히고, 항아리 줄 앞에서 한 번 알린다.
    #[test]
    fn three_tags_lift_the_door_vine_and_the_jars_end_the_seed_cellar() {
        use crate::adventure::AdvEvent;
        use crate::lore::Lore;
        use crate::ventures;
        use crate::wild::{Spot, GARDEN, REGIONS, SEED_CELLAR};
        let mut p = crate::profile::Profile::default();
        for id in ["lift", "trail"] {
            let v = ventures::get(id).unwrap();
            ventures::start(&mut p, v);
            ventures::finish(&mut p, v);
        }
        ventures::start(&mut p, ventures::get("yards").unwrap());
        // 정원: 둔덕 구멍은 길목, 그 앞(`8`)에서 굴로 이어진다.
        let g = World::wild(GARDEN, Some('8'));
        let mouth = g.cellar_mouth().expect("둔덕 구멍");
        let way = REGIONS[GARDEN].way_at(mouth).expect("구멍은 길목");
        assert_eq!(way.to, Spot::Region(SEED_CELLAR));
        assert!(
            g.room.is_solid(mouth - vec2(0.0, 14.0), 3.0),
            "둔덕 등은 막는다"
        );
        assert!(!g.room.is_solid(mouth, 3.0), "구멍 칸은 밟힌다");
        let mut w = World::wild(SEED_CELLAR, Some('1'));
        w.adv.lore = Lore::of(&p);
        w.apply_facts();
        w.wild_walls();
        let tags: Vec<Vec2> = w.cellar_tags().iter().map(|t| t.0).collect();
        assert_eq!(tags.len(), 3);
        let gate = w.cellar_gate();
        assert_eq!(gate.len(), 3);
        let shelf = w.cellar_shelf().expect("항아리 줄");
        assert!(
            w.room.is_solid(gate[1], 3.0),
            "꼬리표 전엔 문 덩굴이 막는다"
        );
        // 막힌 동안은 항아리 줄 앞에 서도 아무 일 없다(벽 너머 — 시험이라 옮겨 놓는다).
        w.player.pos = shelf - vec2(0.0, 14.0);
        w.cellar_tick();
        assert!(w.adv.events.is_empty());
        for (i, q) in tags.iter().enumerate() {
            assert!(w.cellar_gate_shut(), "꼬리표 {i} 전엔 닫힘");
            w.player.pos = *q;
            w.cellar_tick();
            assert!(w.cellar_tags()[i].1, "꼬리표 {i} 주움");
        }
        assert!(!w.cellar_gate_shut());
        assert!(
            !w.room.is_solid(gate[1], 3.0),
            "셋 다 주우면 문 덩굴이 걷힌다"
        );
        w.player.pos = shelf - vec2(0.0, 14.0);
        w.cellar_tick();
        w.cellar_tick();
        let bit = crate::vines::YARD_SEED;
        let n = w
            .adv
            .events
            .iter()
            .filter(|e| **e == AdvEvent::GardenYard(bit))
            .count();
        assert_eq!(n, 1, "항아리 줄은 한 번");
        assert!(crate::lore::record_yard(&mut p, bit));
        // 끝난 기록으로 다시 들어오면 꼬리표도 문 덩굴도 없다.
        let mut again = World::wild(SEED_CELLAR, Some('1'));
        again.adv.lore = Lore::of(&p);
        again.apply_facts();
        assert!(again.cellar_tags().is_empty());
        assert!(!again.cellar_gate_shut());
        assert!(!again.room.is_solid(gate[1], 3.0));
    }

    /// 물 대는 도랑(0420): 큰 물길을 빼야 북쪽으로 건너고, 가운데 갈래를 먼저 채우면 서쪽 방이 막히고, 갈래 셋에 물이 다
    /// 오르면 한 번 알린다. 끝난 기록으로 다시 지으면 갈래 셋은 찬 채.
    #[test]
    fn three_branches_watered_end_the_ditch_and_the_middle_one_gates_the_west_room() {
        use crate::adventure::AdvEvent;
        use crate::lore::Lore;
        use crate::ventures;
        use crate::wild::{Spot, DITCH, GARDEN, REGIONS};
        let mut p = crate::profile::Profile::default();
        for id in ["lift", "trail"] {
            let v = ventures::get(id).unwrap();
            ventures::start(&mut p, v);
            ventures::finish(&mut p, v);
        }
        ventures::start(&mut p, ventures::get("yards").unwrap());
        let g = World::wild(GARDEN, Some('7'));
        let mouth = crate::wild::cells_of(REGIONS[GARDEN].rows, crate::vines::DITCH_MOUTH)[0];
        assert_eq!(
            REGIONS[GARDEN].way_at(mouth).map(|w| w.to),
            Some(Spot::Region(DITCH))
        );
        assert!(!g.room.is_solid(mouth, 3.0));
        let mut w = World::wild(DITCH, Some('1'));
        w.adv.lore = Lore::of(&p);
        w.apply_facts();
        let branches = w.ditch_branches();
        assert_eq!(branches.len(), 3, "갈래 셋");
        let s = w.sluices.clone().unwrap();
        let main = (0..s.basins.len()).find(|i| !branches.contains(i)).unwrap();
        assert!(s.basins[main].full, "큰 물길은 처음에 찬다");
        assert!(w.room.is_solid(s.basins[main].cells[0], 2.0));
        for &b in &branches {
            assert!(!s.basins[b].full, "갈래는 처음에 빠져 있다");
            assert_eq!(
                s.latches.iter().filter(|l| l.basin == b).count(),
                1,
                "갈래마다 물목 하나"
            );
        }
        let latch_of = |b: usize| s.latches.iter().position(|l| l.basin == b).unwrap();
        let mut key = 0;
        let mut hit = |w: &mut World, b: usize| {
            key += 1;
            w.sluices.as_mut().unwrap().hit(latch_of(b), key);
            for _ in 0..((crate::tuning::SLUICE_TURN + 0.2) * 60.0) as usize {
                w.sluice_tick(1.0 / 60.0);
                w.ditch_tick();
            }
        };
        // 가운데 갈래 = 서쪽 방으로 드는 유일한 길(그 바닥이 막히면 서쪽 방 칸은 가운데 방에서 닿지 않는다).
        let middle = branches
            .iter()
            .copied()
            .find(|&b| {
                let c = s.basins[b].cells[0];
                c.x > 10.0 * 16.0 && c.x < 14.0 * 16.0
            })
            .expect("가운데 방 서쪽 벽의 갈래");
        hit(&mut w, middle);
        assert!(
            w.room.is_solid(s.basins[middle].cells[0], 2.0),
            "채우면 막는다"
        );
        hit(&mut w, middle);
        assert!(
            !w.room.is_solid(s.basins[middle].cells[0], 2.0),
            "다시 치면 빠진다"
        );
        hit(&mut w, main);
        assert!(
            !w.room.is_solid(s.basins[main].cells[0], 2.0),
            "큰 물길을 빼면 건넌다"
        );
        for (k, &b) in branches.iter().enumerate() {
            hit(&mut w, b);
            let n = w
                .adv
                .events
                .iter()
                .filter(|e| **e == AdvEvent::GardenYard(crate::vines::YARD_DITCH))
                .count();
            assert_eq!(n, usize::from(k == 2), "셋째 갈래에서 한 번");
        }
        assert!(crate::lore::record_yard(&mut p, crate::vines::YARD_DITCH));
        let mut again = World::wild(DITCH, Some('1'));
        again.adv.lore = Lore::of(&p);
        again.apply_facts();
        let s2 = again.sluices.as_ref().unwrap();
        assert!(crate::vines::ditches_watered(s2, &branches));
    }

    #[test]
    fn rolling_a_screen_grows_a_path_and_hanging_it_pushes_off_whoever_stands_there() {
        let mut w = World::wild(crate::wild::GARDEN, Some('3'));
        let v = w.vines.as_ref().expect("정원엔 볕과 자람");
        let si = v.screens.iter().position(|s| s.cell == (34, 3)).unwrap();
        let path: Vec<Vec2> = v
            .vines
            .iter()
            .filter(|vi| !vi.wall && v.screens[si].shades(vi.cell))
            .map(|vi| vi.at)
            .collect();
        assert!(path.len() >= 3);
        assert!(
            path.iter().all(|p| w.room.is_solid(*p, 5.0)),
            "그늘의 도랑은 막는다"
        );
        // 걷는다 → 4초 뒤 길.
        assert!(w.vines.as_mut().unwrap().hit(si, 1));
        run(&mut w, crate::tuning::VINE_GROW + 0.1);
        assert!(
            path.iter().all(|p| !w.room.is_solid(*p, 5.0)),
            "다 자라면 건넌다"
        );
        // 길 위에 서서 다시 편다 → 다 시들면 가까운 땅으로.
        w.player.pos = path[0];
        assert!(w.vines.as_mut().unwrap().hit(si, 2));
        run(&mut w, crate::tuning::VINE_WITHER - 0.2);
        assert_eq!(w.player.pos, path[0], "시드는 동안은 그대로");
        run(&mut w, 0.4);
        assert_ne!(w.player.pos, path[0]);
        assert!(!w.room.is_solid(w.player.pos, 5.0), "밀려난 자리는 땅");
    }

    /// 세 곳의 풀(0417): 수관을 다 풀고 돌담 어귀에 서면 `GardenArrive` 한 번. `trail`을 하는 중이면 씨앗을 줍고(닿으면),
    /// 들고 있는 씨앗의 꼬리표 자리에서만 심기가 뜨고, 셋 다 심으면 돌담 틈이 4초 뒤 길 — `Fact::Sown` 한 번.
    #[test]
    fn three_seeds_planted_open_the_wall_and_end_the_trail() {
        use crate::adventure::{AdvEvent, Interact};
        use crate::lore::Lore;
        use crate::ventures::{self, Fact};
        let mut p = crate::profile::Profile::default();
        for id in ["lift"] {
            let v = ventures::get(id).unwrap();
            ventures::start(&mut p, v);
            ventures::finish(&mut p, v);
        }
        let mut w = World::wild(crate::wild::GARDEN, Some('1'));
        w.adv.lore = Lore::of(&p);
        w.apply_facts();
        let gap = w.trail_gap().expect("돌담 틈");
        assert!(w.room.is_solid(gap, 5.0), "심기 전엔 무너진 돌이 막는다");
        for _ in 0..((t::CANOPY_ARRIVE_WAIT + 0.5) / t::TICK_DT) as usize {
            w.tick(&Actions::default());
        }
        let told = |w: &World, e: AdvEvent| w.adv.events.iter().filter(|x| **x == e).count();
        assert_eq!(told(&w, AdvEvent::GardenArrive), 1);
        // 앱이 `trail`을 시작한다 → 도토가 돌담 앞에.
        ventures::start(&mut p, ventures::get("trail").unwrap());
        w.adv.lore = Lore::of(&p);
        w.apply_facts();
        assert!(w
            .folk_here()
            .iter()
            .any(|(f, _)| *f == crate::lore::Folk::Doto));
        let beds: Vec<Vec2> = w.trail_beds().iter().map(|b| b.0).collect();
        w.player.pos = beds[0];
        assert_ne!(
            w.interactable(),
            Some(Interact::Plant(0)),
            "들지 않은 씨앗은 못 심는다"
        );
        for (i, (q, _)) in w.trail_seeds().into_iter().enumerate() {
            w.player.pos = q;
            w.sow_tick();
            assert_eq!(w.sowing.unwrap().seeds[i], crate::vines::Seed::Carried);
        }
        for (i, b) in beds.iter().enumerate() {
            w.player.pos = *b;
            assert_eq!(w.interactable(), Some(Interact::Plant(i)));
            assert!(w.interact_anchor().is_some(), "심기 말풍선 자리(0457)");
            w.plant(i);
        }
        assert!(w.sowing.unwrap().done());
        w.player.pos = beds[1];
        w.adv.events.clear();
        run(&mut w, t::VINE_GROW + 0.1);
        assert!(!w.room.is_solid(gap, 5.0), "덩굴 길이 섰다");
        assert_eq!(told(&w, AdvEvent::Venture(Fact::Sown)), 1);
        // 끝난 뒤 다시 지은 정원은 길이 서 있는 채.
        ventures::finish(&mut p, ventures::get("trail").unwrap());
        let mut again = World::wild(crate::wild::GARDEN, Some('1'));
        again.adv.lore = Lore::of(&p);
        again.apply_facts();
        assert!(!again.room.is_solid(gap, 5.0));
        assert!(again
            .folk_here()
            .iter()
            .all(|(f, _)| *f != crate::lore::Folk::Doto));
    }
}
