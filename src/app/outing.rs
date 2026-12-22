//! 2장 나들이(0333): 야영 자리의 물건(0356 — 모닥불·좌판 깔개·지도 돌·마을 길 표지·노란 끈 막대)과 들판의 일.
//! 쉬면 체력이 다 차고 쓰러지면 여기서 깬다(`World::rest_at`), 기록에 `c2.camp.<자리>.<몇째>`.

use super::*;
use crate::atlas::{self, SITES};
use crate::world::CampThing;

impl App {
    /// 야영 자리의 물건(0356)을 썼다: 모닥불 = 쉬기, 좌판 깔개 = 포포의 좌판, 지도 돌 = 걷는 지도, 표지 = 마을로,
    /// 노란 끈 막대 = 건너가기. 0333의 쉬기 창 줄 하나하나가 물건 하나다.
    pub(super) fn use_camp(&mut self, camp: usize, thing: CampThing) {
        let site = self.world.adv.region.and_then(atlas::site_of_region);
        match thing {
            CampThing::Fire => {
                self.world.rest_at(camp);
                if let Some(key) = self.camp_key(camp) {
                    self.profile.set(&key);
                }
                // 나루에서 쉬면 밤이 온다(W-4, 0364): `ferry`를 시작하고 — 쉰 자리가 밤의 이어하기 자리다.
                let night = self.world.adv.region == Some(crate::wild::FERRY)
                    && crate::lore::record_ferry_night(&mut self.profile);
                // 고개 밑 야영에서 쉬면 사람들이 온다(B-3, 0436): `gather`를 시작하고 — 모닥불 둘레에 선다(`STANDS`).
                let gather = self.world.adv.region == Some(crate::wild::CLIMB)
                    && crate::lore::record_gather(&mut self.profile);
                if night || gather {
                    self.sync_lore();
                }
                // 쉰 자리가 이어하기의 자리다(0333): 기록과 나들이를 함께 적는다.
                self.save_progress(true);
                self.world.juice.toast = Some((|s| s.toast_rested, 3.0));
                self.sfx.play(crate::sfx::Id::Heal);
                // 쉬고 나면 모닥불 곁의 긴 이야기 한 토막(0357, BG3의 야영 대화) — 걷는 동안의 수다를 끊고 이것만.
                self.world.chatter.now = None;
                if night {
                    self.world.juice.toast = None;
                    let c = cutscene::water_night(&self.world);
                    self.play(c);
                } else if gather {
                    self.world.juice.toast = None;
                    let c = cutscene::beyond_gather(&self.world);
                    self.play(c);
                } else if let Some(b) = self.world.banter_pick(crate::banter::When::Rest) {
                    self.world.chatter.said.push(b.id);
                    let c = cutscene::hill_camp_talk(&self.world, b);
                    self.play(c);
                    self.banter_said(b.id);
                }
            }
            CampThing::Hop => match self.hop_target(camp) {
                Some(c) => {
                    // 건너간 자리에서 쉰 것으로(체력·깰 자리) — 건너가기는 쉬기의 한 갈래다.
                    self.world.hop_to(c);
                    self.world.rest_at(c);
                    self.save_progress(true);
                    self.sfx.play(crate::sfx::Id::Heal);
                }
                None => self.world.juice.toast = Some((|s| s.toast_no_hop, 3.0)),
            },
            CampThing::Stall => {
                self.world.freeze();
                self.shop_cursor = 0;
                self.shop_ask = None;
                self.shop_msg = None;
                self.scene = Scene::Shop;
            }
            CampThing::Pack => self.open_pick(super::pick::Pick::Camp(camp)),
            CampThing::Map => {
                if let Some(s) = site {
                    self.open_atlas(s);
                }
            }
            CampThing::Sign => {
                // 마을 모습은 기록의 함수다(0307 R41) — 개발 줄이나 이어하기로 들판에서 시작했으면 들고 나온 모습이 없어
                // 표지가 제자리였다(◆4 사장 "마을로 돌아가기는 제자리"). 떠나기 직전에 기록에서 다시 만든다.
                self.world.adv.left_village = Some(self.village_state());
                if let Some(way) = SITES[atlas::VILLAGE].enter {
                    self.world.atlas_enter(way);
                }
            }
        }
    }

    /// 건너갈 야영 자리: 이 지역의 샛길이 다 지도에 들어갔으면, 서 있는 자리(`from`) 다음으로 쉬어 본 자리(차례로 돈다).
    /// 앱이 따로 쥔 "마지막에 쓴 자리"로 세면 지역을 건넌 뒤 옛 지역의 번호로 세어 제자리를 가리키기도 했다(3차 QA, 0390).
    pub(super) fn hop_target(&self, from: usize) -> Option<usize> {
        let site = self.world.adv.region.and_then(atlas::site_of_region)?;
        if !crate::errands::hops_here(site, &self.world.adv.lore) {
            return None;
        }
        let n = self.world.camps().len();
        (1..n)
            .map(|k| (from + k) % n)
            .find(|&c| self.camp_key(c).is_some_and(|k| self.profile.flag(&k)))
    }

    /// 이 지역의 `camp`째 야영 자리의 기록 키(S9 `c2.camp.<자리>.<몇째>`) — 한 자리의 지도가 여럿이면 번호를 이어 센다
    /// (`wild::camp_base`, 물가 숲 아랫마을·둑 밑·나루).
    fn camp_key(&self, camp: usize) -> Option<String> {
        let r = self.world.adv.region?;
        let id = SITES[atlas::site_of_region(r)?].id?;
        Some(atlas::camp_key(id, crate::wild::camp_base(r) + camp))
    }

    /// 야영 자리에 닿았다(S2 "감", 0333): 그 지역이 지도에 이름과 그림으로, 그 자리는 곧장 갈 수 있는 자리로 적는다.
    pub(super) fn camp_reached(&mut self, camp: usize) {
        let Some(id) = self
            .world
            .adv
            .region
            .and_then(atlas::site_of_region)
            .and_then(|s| SITES[s].id)
        else {
            return;
        };
        let known = self
            .profile
            .raise(&atlas::place_key(id), atlas::Know::Known as u32);
        let camp = self.camp_key(camp).is_some_and(|k| self.profile.set(&k));
        if known || camp {
            self.save_profile();
        }
    }

    /// 사건을 끝내는 일이 일어났다(0334): 지금 지역의 자리에서 그 일로 끝나는 사건을 기록에 끝낸다(드러나는 것까지).
    pub(super) fn venture_fact(&mut self, f: crate::ventures::Fact) {
        let Some(site) = self.world.adv.region.and_then(atlas::site_of_region) else {
            return;
        };
        // 나루의 밤 토막(0364·0365): 지켜 냈다(털렸어도) — 사건은 아직 하는 중. 선착의 짐(첫 토막)이면 밧줄이 풀리고
        // (W-4b, 장면 끝에 배에 뛰어오른다 `Cue::Boat`), 떠내려가는 배(둘째)면 섬에 닿는다(장면 끝에 섬으로 내린다).
        let drift = self.world.adv.region == Some(crate::wild::DRIFT);
        if f == crate::ventures::Fact::GuardEnded
            && site == atlas::WATER
            && crate::lore::record_ferry_part(&mut self.profile, if drift { 2 } else { 1 })
        {
            self.sync_lore();
            // 짐은 배에 실려 떠났다·섬에 내렸다(`lore::guard_gone`).
            self.world.apply_facts();
            self.save_progress(true);
            let c = if drift {
                cutscene::water_ashore(&self.world)
            } else {
                cutscene::water_rope(&self.world)
            };
            self.play(c);
            return;
        }
        // 새 승강대의 첫 오름을 지켜 냈다(C-6 끝, 0411 — 갉혔어도 줄이 둘이라 하나가 잡는다): 꼭대기에 닿는다
        // (장면 끝의 `Cue::Lift`로 꼭대기에 내린다 — 거기 서면 `Fact::Summit`).
        if f == crate::ventures::Fact::GuardEnded
            && self.world.adv.region == Some(crate::wild::LIFT)
            && crate::lore::record_lift_part(&mut self.profile, 1)
        {
            let held = self
                .world
                .guard
                .as_ref()
                .is_none_or(|g| g.end != Some(crate::wild::GuardEnd::Lost));
            self.sync_lore();
            self.world.apply_facts();
            self.save_progress(true);
            self.play(cutscene::canopy_lift_arrive(&self.world, held));
            return;
        }
        // 연결 자리 하나를 지켰다(C-3, 갉혔어도 — 줄은 다시 감으면 된다): 다음 말뚝으로, 셋째면 `knots` 끝.
        if f == crate::ventures::Fact::GuardEnded
            && site == atlas::CANOPY
            && self.world.adv.lore.stage("knots") == crate::ventures::Stage::Doing
        {
            let held = self
                .world
                .guard
                .as_ref()
                .is_none_or(|g| g.end != Some(crate::wild::GuardEnd::Lost));
            let n = crate::ventures::part(&self.profile, "knots") + 1;
            crate::lore::record_knot(&mut self.profile, n);
            self.sync_lore();
            self.world.apply_facts();
            self.save_progress(true);
            let c = if n >= 3 {
                cutscene::canopy_knots_end(&self.world)
            } else {
                cutscene::canopy_knot_tied(&self.world, n, held)
            };
            self.play(c);
            return;
        }
        let Some(v) = crate::ventures::finish_on(&mut self.profile, site, f) else {
            return;
        };
        self.sync_lore();
        if self.keeps_story() {
            self.save_profile();
        }
        // 바람 너머의 첫 줄을 건넜다(B-1 끝, 0432): 포포의 한마디 — 줄 위에서는 버티지 말고 잦아들 때.
        if v.id == "offmap" {
            // 그 뒤 고치 셋 곁(B-2)을 같은 월드에서 알릴 수 있게.
            self.world.beyond_told = false;
            self.save_progress(true);
            self.play(cutscene::beyond_crossed(&self.world));
        }
        // 고치 셋을 다 풀었다(B-2 끝, 0433 — 털렸어도 풀리는 것은 시간이다): 여행자들이 위의 큰 분을 말한다.
        if v.id == "caught" {
            self.world.apply_facts();
            self.save_progress(true);
            self.play(cutscene::beyond_freed(&self.world));
        }
        // 모인 뒤 바람 고개에 들어섰다(B-3 끝, 0436): 미루·수수·까치 내외가 말뚝 곁에 선다(`STANDS`) — 고개가 이어하기 자리.
        if v.id == "gather" {
            self.save_progress(true);
        }
        // 개미 굴 터를 비우면(`runner`) 떨어뜨린 가방과 쪽지(프롤로그 P-4, 0336).
        if v.id == "runner" {
            self.play(cutscene::prologue_bag(&self.world));
        }
        // 둥지 어귀의 물결이 끝났다(H-4 끝, 0347): 무리 속 작은 들쥐가 바람이 꺾이는 데를 말한다.
        if v.id == "herd" {
            let held = self
                .world
                .guard
                .as_ref()
                .is_none_or(|g| g.end != Some(crate::wild::GuardEnd::Lost));
            self.play(cutscene::herd_end(&self.world, held));
        }
        // 황새가 주저앉았다(H-6, 0349): 제 둥지를 푼다.
        if v.id == "stork" {
            self.play(cutscene::stork_end(&self.world));
        }
        // 다루의 물벽에 떠밀려 나루에 닿았다(W-3 끝, M5-2): 떠내려간 내레이션과 포포의 한마디. 여기가 이어하기 자리다.
        if v.id == "jam" {
            self.save_progress(true);
            self.play(cutscene::water_washed(&self.world));
        }
        // 다루가 꼬리를 내렸다(W-7, 0374): 물문을 낸다 — 장면 속 `Cue::Gate`가 물문을 열고 서쪽 못가의 물을 뺀다.
        if v.id == "beaver" {
            self.save_progress(true);
            self.play(cutscene::water_gate(&self.world));
        }
        // 까치 내외가 둘 다 물러났다(C-5, 0410): 둥지 위에 앉아 떠든다 → 포포의 흥정. 여기가 이어하기 자리다.
        if v.id == "magpie" {
            self.save_progress(true);
            self.play(cutscene::canopy_magpie_bargain(&self.world));
        }
        // 꼭대기에 닿았다(C-7, 0411): 내려다본 숲과 둥근 터, 까치가 떨군 나무 조각. 여기가 이어하기 자리다.
        if v.id == "lift" {
            self.save_progress(true);
            self.play(cutscene::canopy_lift_top(&self.world));
        }
        // 돌담 틈의 덩굴이 다 섰다(G-1 끝, 0417): 담을 넘는 길. 여기가 이어하기 자리다.
        // 담 안에 들면 뜰 셋(`yards`, 0418)이 바로 열린다 — 아무 차례로.
        if v.id == "trail" {
            if let Some(y) = crate::ventures::get("yards") {
                crate::ventures::start(&mut self.profile, y);
                self.sync_lore();
                self.world.apply_facts();
            }
            self.save_progress(true);
            self.play(cutscene::garden_sown(&self.world));
        }
        // 어치 토리가 물러나 참나무 가지에 앉았다(G-4, 0423): 도토와 토리, "적어 갈 애가 있어" → 어치의 푸른 깃.
        // 여기가 이어하기 자리다.
        // 그 뒤엔 건네받은 자리(`handover`, 0424)가 바로 열린다 — 도토가 참나무 곁에서 기다린다.
        if v.id == "jay" {
            if let Some(h) = crate::ventures::get("handover") {
                crate::ventures::start(&mut self.profile, h);
                self.sync_lore();
            }
            self.save_progress(true);
            self.play(cutscene::garden_jay_end(&self.world));
        }
        // 셋째 줄을 말뚝에 걸었다(B-6 끝, 0437): 까치 내외가 줄 끝을 물고 올라가고, 줄이 다리가 된다. 여기가 이어하기 자리다.
        // 그 뒤엔 줄다리(`bridge`, 0440)가 바로 열린다 — 장면 끝에 할배가 다리 한끝에 가 앉는다.
        if v.id == "warden" {
            if let Some(b) = crate::ventures::get("bridge") {
                crate::ventures::start(&mut self.profile, b);
                self.sync_lore();
            }
            self.save_progress(true);
            self.play(cutscene::beyond_warden_end(&self.world));
        }
        // 섬의 구멍을 다 막았다(W-4 끝, 0366): 날이 샌다 — 미루가 젖은 채 배에 걸터앉고, 끝에 배로 나루에 돌아간다.
        if v.id == "ferry" {
            self.save_progress(true);
            self.play(cutscene::water_dawn(&self.world));
        }
    }

    /// 섬의 솟는 구멍이 열렸다(0366): 셋째 토막을 처음 맞으면 포포가 구멍을 가리킨다(W-4 "바닥에서 물이 솟아") —
    /// 토막을 적어 두어 쓰러져 다시 섰을 때는 말없이 다시 열린다.
    pub(super) fn seep_open(&mut self) {
        if crate::ventures::part(&self.profile, "ferry") != 2 {
            return;
        }
        let c = cutscene::water_seeps(&self.world);
        if crate::lore::record_ferry_part(&mut self.profile, 3) {
            self.sync_lore();
            self.save_progress(true);
        }
        self.play(c);
    }

    /// 수관 마을 밑동에 닿았다(C-1, 0384): `fall`을 먼저 적어 하미가 바구니 곁에 서게 하고(`STANDS`), 장면을 튼다.
    pub(super) fn canopy_arrive(&mut self) {
        let Some(v) = crate::ventures::get("fall") else {
            return;
        };
        if !crate::ventures::start(&mut self.profile, v) {
            return;
        }
        self.sync_lore();
        self.save_progress(true);
        self.play(cutscene::canopy_fall(&self.world));
    }

    /// 뜰 셋(0418): 화단 하나·뜰 하나를 기록한다. 뜰 몫이 새로 끝났으면 그 한마디(G-2), 셋 다면 참나무의 덩굴이 걷히는 장면.
    pub(super) fn garden_yard(&mut self, bit: u8) {
        let before = self.world.adv.lore.yard_bits();
        if !crate::lore::record_yard(&mut self.profile, bit) {
            return;
        }
        self.sync_lore();
        self.world.apply_facts();
        self.save_progress(true);
        let after = self.world.adv.lore.yard_bits();
        let new = (after & !before) & crate::vines::YARDS_ALL;
        let Some(yard) = (0..3u8).find(|b| new & 1 << b != 0) else {
            return;
        };
        let all = self.world.adv.lore.stage("yards") == crate::ventures::Stage::Done;
        self.play(cutscene::garden_yard(&self.world, yard, all));
    }

    /// 잊힌 정원의 돌담 어귀에 처음 섰다(G-1, 0417): `trail`을 먼저 적어 도토가 돌담 앞에 서게 하고(`STANDS`), 장면을 튼다.
    pub(super) fn garden_arrive(&mut self) {
        let Some(v) = crate::ventures::get("trail") else {
            return;
        };
        if !crate::ventures::start(&mut self.profile, v) {
            return;
        }
        self.sync_lore();
        self.world.apply_facts();
        self.save_progress(true);
        self.play(cutscene::garden_trail(&self.world));
    }

    /// 바람 너머 오르막의 첫 줄 앞에 섰다(B-1, 0432): `offmap`을 먼저 적어 모모가 고개 밑에 앉게 하고(`STANDS`), 장면을 튼다.
    pub(super) fn beyond_arrive(&mut self) {
        let Some(v) = crate::ventures::get("offmap") else {
            return;
        };
        if !crate::ventures::start(&mut self.profile, v) {
            return;
        }
        self.sync_lore();
        self.save_progress(true);
        // 첫 줄을 건넜나는 시작한 뒤부터 본다 — 같은 월드에서 다시 알릴 수 있게.
        self.world.beyond_told = false;
        self.play(cutscene::beyond_offmap(&self.world));
    }

    /// 줄에 걸린 여행자 셋 곁에 섰다(B-2, 0433): `caught`를 시작하고 장면을 튼다 — 장면이 닫히면 곁이라 바로 지키기가 시작된다
    /// (`lore::guard_open`).
    pub(super) fn beyond_caught(&mut self) {
        let Some(v) = crate::ventures::get("caught") else {
            return;
        };
        if !crate::ventures::start(&mut self.profile, v) {
            return;
        }
        self.sync_lore();
        self.save_progress(true);
        self.play(cutscene::beyond_caught(&self.world));
    }

    /// 줄다리 한끝의 할배 곁에 섰다(B-7, 0440): 첫 토막을 적고 장면을 튼다 — "넘어간 걸 세신 거예요".
    pub(super) fn bridge_head(&mut self) {
        if !crate::lore::record_bridge_part(&mut self.profile, 1) {
            return;
        }
        self.sync_lore();
        self.save_progress(true);
        self.play(cutscene::beyond_bridge_head(&self.world));
    }

    /// 줄다리를 건넜다(B-8, 0440): `bridge`를 끝내고 다리 위 장면을 튼다 — 고개 너머를 보고, 큰 날개 그림자가 지나간다.
    /// 마을로 돌아가는 맺음은 E-1에서.
    pub(super) fn bridge_end(&mut self) {
        let Some(v) = crate::ventures::get("bridge") else {
            return;
        };
        if crate::ventures::stage(&self.profile, "bridge") != crate::ventures::Stage::Doing {
            return;
        }
        crate::ventures::finish(&mut self.profile, v);
        // 맺음(E-1, 0441)이 시작된다 — 길머리에 보리가 나와 있고, 선반엔 매듭 끈.
        if let Some(home) = crate::ventures::get("home") {
            crate::ventures::start(&mut self.profile, home);
        }
        self.sync_lore();
        self.save_progress(true);
        self.play(cutscene::beyond_bridge_end(&self.world));
    }

    /// 가지 층 광장에 닿았다(C-2, 0406): `quarrel`을 시작하고 다투는 마을 장면을 튼다 — 장면 끝의 번쩍(`Cue::NestGlint`)이
    /// `Fact::NestSeen`을 내 `quarrel`을 끝낸다.
    pub(super) fn canopy_plaza(&mut self) {
        let Some(v) = crate::ventures::get("quarrel") else {
            return;
        };
        if !crate::ventures::start(&mut self.profile, v) {
            return;
        }
        self.sync_lore();
        self.save_progress(true);
        self.play(cutscene::canopy_quarrel(&self.world));
    }

    /// 기다리는 주인 앞(싸움터 안)에 섰다(H-5, 0349 · W-6, 0373 · C-4 0410 · G-3 0423): 장면을 짓고, 그 자리의 주인 일(`stork`·`beaver`)을
    /// 시작한다 — 장면이 끝나면 주인이 깬다(`World::keeper_tick`).
    pub(super) fn keeper_near(&mut self) {
        let site = crate::lore::site_of(self.world.adv.region);
        let c = if self.world.keeper_kind() == crate::enemy::Kind::Warden {
            cutscene::beyond_warden_open(&self.world)
        } else if self.world.keeper_kind() == crate::enemy::Kind::Jay {
            cutscene::garden_jay_open(&self.world)
        } else if self.world.keeper_kind() == crate::enemy::Kind::Beaver {
            cutscene::water_beaver_open(&self.world)
        } else if self.world.is_duo() {
            cutscene::canopy_magpie_open(&self.world)
        } else {
            cutscene::stork_open(&self.world)
        };
        if crate::lore::record_keeper_near(&mut self.profile, site) {
            self.sync_lore();
            if self.keeps_story() {
                self.save_profile();
            }
        }
        self.play(c);
    }

    /// 조청 할배 싸움 한가운데의 한 순간(B-5·B-6, 0437): `warden`을 하는 중일 때만(개발 지도의 싸움은 말 없이).
    pub(super) fn warden_beat(&mut self, b: crate::adventure::WardenBeat) {
        if self.world.adv.lore.stage("warden") != crate::ventures::Stage::Doing {
            return;
        }
        self.play(cutscene::beyond_warden_beat(&self.world, b));
    }

    /// 지키기 한가운데의 한 순간(H-4, 0347): 그 자리의 `herd`가 하는 중일 때만 말을 튼다(개발 지도의 지키기는 말 없이).
    pub(super) fn guard_beat(&mut self, b: crate::adventure::GuardBeat) {
        use crate::adventure::GuardBeat;
        // 연결 자리(C-3)의 지키기가 시작됐다: 몇째 자리인가로 수수의 말.
        let knotting = self.world.adv.lore.stage("knots") == crate::ventures::Stage::Doing;
        if b == GuardBeat::Knot {
            if knotting {
                let part = crate::ventures::part(&self.profile, "knots");
                self.play(cutscene::canopy_knot_begin(&self.world, part));
            }
            return;
        }
        // 셋째 연결 자리에서 처음 함께 쳤다(0408).
        if b == GuardBeat::Together && knotting {
            self.play(cutscene::canopy_pull_cheer(&self.world));
            return;
        }
        // 오르는 바구니의 지키기가 시작됐다(T4, 0411): 수수의 외침.
        if b == GuardBeat::Lift {
            self.play(cutscene::canopy_lift_wasps(&self.world));
            return;
        }
        let doing = crate::lore::site_of(self.world.adv.region).is_some()
            && self.world.adv.lore.stage("herd") == crate::ventures::Stage::Doing;
        if !doing {
            return;
        }
        let c = match b {
            GuardBeat::Teach => cutscene::herd_teach(&self.world),
            GuardBeat::Together => cutscene::herd_cheer(&self.world),
            GuardBeat::Knot | GuardBeat::Lift => return,
        };
        self.play(c);
    }

    /// 2장 들판의 모습을 기록에 맞춘다(0342): 누가 서 있고 무엇이 아직 읽을 것인가(`lore::Lore::of`).
    pub(super) fn sync_lore(&mut self) {
        self.world.adv.lore = crate::lore::Lore::of(&self.profile).walked_by(self.world.character);
        // 들판에 나가 있으면 돌아갈 마을의 모습도 기록에서(마을로 가는 길목·표지가 쓴다).
        if self.world.adv.region.is_some() && self.world.adv.village.is_none() {
            self.world.adv.left_village = Some(self.village_state());
        }
        // 수수가 단 주머니(S7b G4, 0412): C-6에서 기록이 바뀌면 바로 칸이 는다.
        let pockets = crate::lore::charm_pockets(&self.profile);
        if self.world.inv.pockets != pockets {
            self.world.inv.pockets = pockets;
            self.world.refresh_stats();
        }
        self.sync_hand();
        // 기록이 동행을 부르면 그 자리에 바로 선다 — 장면이 월드를 얼리는 동안에도 보이게(H-4의 모모, 0347).
        self.world.sync_companion();
        // 선반·방울 기둥이 막 섰으면(장면 끝에 기록이 바뀐다) 걸어서 지나가지 못하게(QA 0459).
        self.world.refresh_shelf_walls();
        // 한 번 한 수다는 런을 넘어 다시 하지 않는다(0357) — 기록이 정본, 월드는 사본만.
        self.world.chatter.said = crate::banter::BANTERS
            .iter()
            .filter(|b| self.profile.flag(&crate::banter::key(b.id)))
            .map(|b| b.id)
            .collect();
    }

    /// 낀 배운 손(0471): 기록에서 월드로 — 지역이 풀리거나 가방에서 바꾸면 바로.
    pub(super) fn sync_hand(&mut self) {
        self.world.learned_hand = crate::hands::held(&self.profile, self.world.character)
            .map(|i| crate::hands::HANDS[i].who);
        // 새로 배웠으면 한 줄(장면이 끝난 뒤 월드가 돌 때 보인다).
        let n = crate::hands::count(&self.profile);
        if n > self.hands_known {
            self.world.juice.toast = Some((|s| s.toast_hand, 4.0));
        }
        self.hands_known = n;
    }

    /// 동행 수다 한 마당이 끝났다(0357).
    pub(super) fn banter_said(&mut self, id: &'static str) {
        self.profile.set(&crate::banter::key(id));
        if self.keeps_story() {
            self.save_profile();
        }
    }

    /// 들판의 사람에게 말 걸기(0342): 무엇을 할지는 `lore::meet` 한 곳. 장면은 기록을 고치기 전에 짠다 —
    /// 모모는 `tracks`가 끝나면 월드의 자리를 비우므로, 그 전의 자리에서 장면 배우로 선다.
    pub(super) fn meet_folk(&mut self, who: crate::lore::Folk) {
        use crate::lore::Meet;
        let m = crate::lore::meet(
            who,
            crate::lore::site_of(self.world.adv.region),
            &self.world.adv.lore,
        );
        let c = match m {
            Meet::RamiFirst => cutscene::hill_rami(&self.world),
            Meet::RamiChat => {
                self.folk_n += 1;
                cutscene::hill_rami_chat(&self.world, self.folk_n - 1)
            }
            Meet::MomoFirst => cutscene::hill_momo(&self.world),
            Meet::MomoHerd => cutscene::herd_open(&self.world),
            Meet::Home => cutscene::hill_home(&self.world, who),
            Meet::DuduChat => {
                self.folk_n += 1;
                cutscene::hill_dudu_chat(&self.world, self.folk_n - 1)
            }
            Meet::RamiPaths => cutscene::hill_paths_ask(&self.world),
            Meet::MiruFirst => cutscene::water_miru(&self.world),
            Meet::MiruChat => {
                self.folk_n += 1;
                cutscene::water_miru_chat(&self.world, self.folk_n - 1)
            }
            Meet::MomoPass => {
                self.folk_n += 1;
                cutscene::beyond_momo_chat(&self.world, self.folk_n - 1)
            }
            Meet::Gathered(f) => cutscene::beyond_gathered(&self.world, f),
            Meet::MomoWait => {
                self.folk_n += 1;
                cutscene::water_momo_chat(&self.world, self.folk_n - 1)
            }
            Meet::DaruChat => cutscene::water_daru_chat(&self.world),
            Meet::KongiCome => cutscene::water_kongi(&self.world),
            Meet::KongiStep => cutscene::water_step(
                &self.world,
                self.world.adv.lore.stage("weir") < crate::ventures::Stage::Done,
            ),
            Meet::RamiBoard => {
                self.folk_n += 1;
                cutscene::hill_rami_board(&self.world, self.folk_n - 1)
            }
            Meet::GateChat(who) => {
                self.folk_n += 1;
                cutscene::water_gate_chat(&self.world, who, self.folk_n - 1)
            }
            Meet::WaterHome => cutscene::water_home(&self.world),
            Meet::CanopyHome => cutscene::canopy_home(&self.world),
            Meet::GardenHome => cutscene::garden_home(&self.world),
            Meet::BeyondHome => cutscene::beyond_home(&self.world),
            Meet::HamiChat => {
                self.folk_n += 1;
                cutscene::canopy_hami_chat(&self.world, self.folk_n - 1)
            }
            Meet::UpperChat(k) => cutscene::canopy_upper_chat(&self.world, k),
            Meet::KidGift => cutscene::canopy_kid_gift(&self.world),
            Meet::MomoCanopy => {
                self.folk_n += 1;
                cutscene::canopy_momo_chat(&self.world, self.folk_n - 1)
            }
            Meet::SusuChat => {
                self.folk_n += 1;
                cutscene::canopy_susu_chat(&self.world, self.folk_n - 1)
            }
            Meet::DotoFirst => cutscene::canopy_knots_open(&self.world),
            Meet::DotoChat if self.world.adv.region == Some(crate::wild::GARDEN) => {
                cutscene::garden_doto_chat(&self.world)
            }
            Meet::DotoChat => cutscene::canopy_doto_chat(&self.world),
            Meet::Handover => cutscene::garden_handover(&self.world),
            Meet::ToriSeed => cutscene::garden_tori_seed(&self.world),
            Meet::OtterKid => cutscene::water_otter_kid(&self.world),
            Meet::ToriChat => {
                self.folk_n += 1;
                cutscene::garden_tori_chat(&self.world, self.folk_n - 1)
            }
            Meet::RamiGarden => {
                self.folk_n += 1;
                cutscene::garden_rami_chat(&self.world, self.folk_n - 1)
            }
            Meet::NailStand => cutscene::nail_stand(&self.world),
            Meet::NailStep => cutscene::water_nail_step(&self.world),
            Meet::LiftBuild => cutscene::canopy_lift_open(&self.world),
            Meet::MagpieChat => {
                self.folk_n += 1;
                cutscene::canopy_magpie_chat(&self.world, self.folk_n - 1)
            }
        };
        if crate::lore::record_meet(&mut self.profile, m) {
            self.sync_lore();
            // 연결 자리가 열렸다(C-3): 첫 말뚝에 지킬 것이 선다.
            if m == Meet::DotoFirst {
                self.world.apply_facts();
            }
            if self.keeps_story() {
                self.save_profile();
            }
        }
        self.play(c);
    }

    /// 표시 막대에 닿았다(라미의 샛길, 0354): 기록에 적고 포포가 그 자리에서 보이는 것을 말한다.
    pub(super) fn path_seen(&mut self, i: usize) {
        let (fresh, done) = crate::errands::see_path(&mut self.profile, i);
        if !fresh {
            return;
        }
        self.sync_lore();
        if self.keeps_story() {
            self.save_profile();
        }
        self.play(cutscene::hill_path_seen(&self.world, i, done));
    }

    /// 나룻배로 못의 배 댈 곳에 내렸다(0369): 처음이면 기록에(발자국 "다섯 말뚝").
    pub(super) fn docked(&mut self, i: usize) {
        let Some(k) = crate::lore::DOCK_KEYS.get(i) else {
            return;
        };
        if self.profile.set(k) && self.keeps_story() {
            self.save_profile();
        }
    }

    /// 꽃 둔덕의 호박벌을 이겼다 · 큰 풀 속의 방울을 주웠다(0354): 기록에 적고 포포의 한마디.
    pub(super) fn errand_found(&mut self, key: &str, scene: fn(&World) -> Cutscene) {
        if !self.profile.set(key) {
            return;
        }
        self.sync_lore();
        if self.keeps_story() {
            self.save_profile();
        }
        let c = scene(&self.world);
        self.play(c);
    }

    /// 여행자 셋의 짐(0470): 든 짐을 주인 `i`에게 돌려줬다 — 적고, 가려던 곳 한 줄과 지도의 소문 쪽지.
    pub(super) fn give_pack(&mut self, i: usize) {
        if !self.world.give_pack(i) || !crate::errands::return_pack(&mut self.profile, i) {
            return;
        }
        self.sync_lore();
        if self.keeps_story() {
            self.save_profile();
        }
        let c = cutscene::beyond_pack_returned(&self.world, i);
        self.play(c);
    }

    /// 다시 걷기(0465): 새 길 `i`를 처음 밟았다 — 적고 그 길의 장면(넷째면 끝 말까지).
    pub(super) fn new_path_walked(&mut self, i: usize) {
        if !crate::errands::walk_new_path(&mut self.profile, i) {
            return;
        }
        self.sync_lore();
        if self.keeps_story() {
            self.save_profile();
        }
        let c = cutscene::beyond_new_path(&self.world, i);
        self.play(c);
    }

    /// 생태 조사(0428): 든 풀 포기를 꼬리표 자리 `bed`에 꽂아 본다. 맞으면 기록에 적고(일곱이면 포포의 한마디·수첩 한 쪽),
    /// 틀리면 포포가 한 줄 — 포기는 든 채로.
    pub(super) fn graft(&mut self, bed: usize) {
        let Some((i, right)) = self.world.graft(bed) else {
            return;
        };
        if !right {
            let c = cutscene::garden_survey_wrong(&self.world);
            self.play(c);
            return;
        }
        if !crate::errands::sort_plant(&mut self.profile, i) {
            return;
        }
        self.sync_lore();
        if self.keeps_story() {
            self.save_profile();
        }
        if crate::errands::survey_bits(&self.profile) == crate::errands::SURVEY_ALL {
            let c = cutscene::garden_survey_done(&self.world);
            self.play(c);
        }
    }

    /// 수관 생태 조사(0455): 나이테 방의 새김 `i`를 문질렀다 — 기록에 적고 포포가 그림을 읽는다(셋이면 옛 승강대 이야기·수첩 한 쪽).
    pub(super) fn rub_ring(&mut self, i: usize) {
        if !self.world.rub(i) || !crate::errands::rub_ring(&mut self.profile, i) {
            return;
        }
        self.sync_lore();
        if self.keeps_story() {
            self.save_profile();
        }
        let all = crate::errands::rings_bits(&self.profile) == crate::errands::RINGS_ALL;
        let c = cutscene::canopy_ring_carving(&self.world, i, all);
        self.play(c);
    }

    /// 들판의 굴(0355)을 끝까지 다 잡고 나왔다: 기록에 세고, 처음이면 어귀에서 기다린 포포의 한마디.
    /// 이 캐릭터의 그 지역 무기(0358·0452)가 아직 없으면 포포가 건넨다 — 가진 것은 기록 깃발(받는 순간 `take_gifts`가 적는다).
    pub(super) fn cave_cleared(&mut self, region: usize) {
        let Some(key) = crate::errands::cave_key(region) else {
            return;
        };
        let first = self.profile.count(key) == 0;
        self.profile.add(key, 1);
        if self.keeps_story() {
            self.save_profile();
        }
        // 지역의 무기(0358·0452·0458·0463): 언덕은 `hill_weapon`, 물가 숲은 `water_weapon`, 수관은 `canopy_weapon`, 정원은 `garden_weapon`.
        let kind = self.world.character.weapon_kind();
        let weapon = match key {
            crate::errands::CAVE_KEY => crate::equipment::hill_weapon(kind),
            crate::errands::WATER_CAVE_KEY => Some(crate::equipment::water_weapon(kind)),
            crate::errands::CANOPY_CAVE_KEY => Some(crate::equipment::canopy_weapon(kind)),
            crate::errands::GARDEN_CAVE_KEY => Some(crate::equipment::garden_weapon(kind)),
            _ => None,
        };
        let gift = weapon.filter(|&w| {
            let owned = crate::equipment::WEAPONS[w]
                .key
                .is_none_or(|k| self.profile.flag(k))
                || self.inventory.has(w);
            !owned
        });
        if first || gift.is_some() {
            let c = cutscene::hill_cave_back(&self.world, region, first, gift);
            self.play(c);
        }
    }

    /// 포포가 읽을 것을 다 만졌다(0342): 기록 `c2.find.*`에 남기고 포포의 말을 튼다. 낯선 씨앗 셋을 이 읽기로
    /// 다 읽었으면 끝에 한 줄 더.
    pub(super) fn read_done(&mut self, read: usize) {
        use crate::lore::{find_key, Lore, READS, SEEDS};
        let Some(r) = READS.get(read) else {
            return;
        };
        // 둑 밑의 걸린 가지 더미(W-3, M5-2): `jam`을 시작하고 장면 — 끝은 나루에 떠밀려 닿을 때(`venture_fact`).
        // 읽은 것으로 적지 않는다: 장면·떠내려가는 길에 꺼져도 다시 읽으면 처음부터(`lore::READS`의 `open`).
        if read == crate::lore::JAM {
            if let Some(v) = crate::ventures::get("jam") {
                if crate::ventures::start(&mut self.profile, v) {
                    self.sync_lore();
                    if self.keeps_story() {
                        self.save_profile();
                    }
                }
            }
            self.play(cutscene::water_jam(&self.world));
            return;
        }
        // 이 읽기가 든 묶음(낯선 씨앗 셋 · 언덕 꽃 셋 0354 · 마른 개울 셋 M5)을 이것으로 다 읽었나.
        let set: &[usize] = if crate::lore::BLOOMS.contains(&read) {
            &crate::lore::BLOOMS
        } else if crate::lore::DRY.contains(&read) {
            &crate::lore::DRY
        } else {
            &SEEDS
        };
        let seeds = |l: &Lore| set.iter().all(|&k| l.found(k));
        let before = seeds(&self.world.adv.lore);
        let mut fresh = self.profile.set(&find_key(r.id));
        // 바람 아래의 표지(H-7, 0351): 읽으면 `mark`가 시작되고 그 자리에서 끝난다(물가 숲이 보이고 언덕–물가 길이 열린다).
        if read == crate::lore::MARK {
            if let Some(v) = crate::ventures::get("mark") {
                fresh |= crate::ventures::start(&mut self.profile, v);
                fresh |= crate::ventures::finish(&mut self.profile, v);
            }
        }
        // 못 바닥의 돌기둥(W-8, 0374): 읽으면 `pillar`가 시작되고 그 자리에서 끝난다(수관 마을이 보이고 뱃길이 열린다).
        if read == crate::lore::PILLAR {
            if let Some(v) = crate::ventures::get("pillar") {
                fresh |= crate::ventures::start(&mut self.profile, v);
                fresh |= crate::ventures::finish(&mut self.profile, v);
            }
            self.sync_lore();
            if fresh && self.keeps_story() {
                self.save_profile();
            }
            self.play(cutscene::water_pillar(&self.world));
            return;
        }
        // 참나무 뿌리 곁의 방울과 돌(G-6, 0425): 읽으면 `stone`이 시작되고 그 자리에서 끝난다(바람 너머가 보이고 길이 열린다).
        if read == crate::lore::STONE {
            if let Some(v) = crate::ventures::get("stone") {
                fresh |= crate::ventures::start(&mut self.profile, v);
                fresh |= crate::ventures::finish(&mut self.profile, v);
            }
            self.sync_lore();
            if fresh && self.keeps_story() {
                self.save_profile();
            }
            self.play(cutscene::garden_stone(&self.world));
            return;
        }
        // 마른 개울의 셋을 다 읽으면 `dry`가 끝난다(W-2 — 물은 사라진 게 아니라 딴 데로 간다).
        let dry = crate::lore::DRY.contains(&read);
        if dry
            && crate::lore::DRY
                .iter()
                .all(|&k| k == read || self.world.adv.lore.found(k))
        {
            if let Some(v) = crate::ventures::get("dry") {
                fresh |= crate::ventures::finish(&mut self.profile, v);
            }
        }
        self.sync_lore();
        let seeds_done = !before && seeds(&self.world.adv.lore);
        if fresh && self.keeps_story() {
            self.save_profile();
        }
        if dry {
            self.play(cutscene::water_reading(&self.world, read, seeds_done));
            return;
        }
        self.play(cutscene::hill_reading(&self.world, read, seeds_done));
    }

    /// 마을에 들어설 때의 이야기(0336): 프롤로그(P-1~P-3)가 때면 그것, 아니면 늘 하던 한마디.
    /// 기록(뿌리 문 `c2.open` · 사건 `seed` 끝)은 장면을 틀기 전에 적는다 — 장면 도중에 앱이 꺼져도 다음엔 문이 열려 있다.
    /// 월드의 마을 모습은 장면 속 콩이가 뿌리를 밀 때(`Cue::RootOpen`) 기록에 맞춰진다.
    pub(super) fn village_story(&mut self) {
        if self.home_fire() {
            return;
        }
        if !flow::prologue_due(&self.profile, self.world.character) {
            self.say_story(crate::story::When::Village);
            return;
        }
        self.profile.set(crate::profile::key::C2_OPEN);
        if let Some(seed) = crate::ventures::get("seed") {
            crate::ventures::finish(&mut self.profile, seed);
        }
        if self.keeps_story() {
            self.write_profile();
        }
        self.play(cutscene::prologue_root_door(&self.world));
    }

    /// 뿌리 문을 나섰다(0474): 나들이는 이야기 런이다 — 여기서부터 저장·이어하기·통계·쓰러짐이 1장 런과 같은 길로 돈다.
    /// 전에는 앱이 마을(`Scenario::Village`)에 있는 줄 알아 들판의 저장(`recording`)이 모두 건너뛰어졌다. 개발 줄은 그대로.
    pub(super) fn outing_begins(&mut self) {
        if self.current != crate::scenario::Scenario::Village {
            return;
        }
        self.current = crate::scenario::Scenario::Normal;
        // 런을 넘어 남는 뿌리 심장(0327 15)은 런에만 — 이어하기로 돌아온 나들이와 같은 체력으로.
        self.world.inv.kept_hearts = (self.profile.count(crate::profile::key::HEARTS_KEPT) as i32)
            .min(crate::tuning::ROOT_HEART_KEEP);
        self.world.refresh_stats();
        self.world.player.hp = self.world.player.stats.max_hp;
        self.run_time = 0.0;
        self.tally = super::Tally::of(&self.world);
    }

    /// 나들이에서 마을로 돌아왔다(0333): 1장 런이 끝날 때와 같은 셈 — 반딧불·씨앗은 마을에, 텃밭이 한 단계,
    /// 이어하기는 지운다. 마을 모습은 기록에서 다시.
    pub(super) fn outing_home(&mut self) {
        self.keep_run_currency();
        if self.keeps_story() {
            // 텃밭과 언덕의 낯선 씨앗(0354)이 한 단계씩.
            let grew = crate::garden::grow(&mut self.profile);
            // 물문지기(0374): 다루가 풀린 뒤엔 나들이마다 미루와 다루가 바꿔 선다.
            let turned =
                crate::ventures::stage(&self.profile, "beaver") == crate::ventures::Stage::Done;
            if turned {
                self.profile.add(crate::lore::GATE_TURN_KEY, 1);
            }
            if crate::errands::grow(&mut self.profile) || grew || turned {
                self.write_profile();
            }
            self.clear_run();
        }
        // 마을에 들었다(0474): 뿌리 문을 나설 때 이야기 런으로 바꾼 것을 되돌린다.
        if self.recording() {
            self.current = crate::scenario::Scenario::Village;
        }
        self.sync_village();
        self.home_fire();
    }

    /// 다녀왔습니다(E-1, 0441)·꽃씨(E-2, 0443)의 마을 쪽: 길머리 장면을 본 뒤 처음 마을에 들면 저녁 모닥불 장면을 튼다.
    /// 장면 안의 물음에 답하면(`answered`) `home`이 끝난다 — 그 전에 앱이 꺼지면 다음 마을에서 장면을 처음부터. 틀었으면 true.
    fn home_fire(&mut self) -> bool {
        if !flow::home_fire_due(&self.profile, self.world.character) {
            return false;
        }
        self.play(cutscene::beyond_home_fire(
            &self.world,
            &crate::endings::Epilogue::of(&self.profile),
        ));
        true
    }

    /// 새 사람들의 등불(0472): 곁의 등불에 나눠 줄지 포포가 묻는다.
    pub(super) fn ask_road_lamp(&mut self, i: usize) {
        // 들고 있는 반딧불도 낼 수 있다 — 고르면 그때 마을로 보낸 셈 치고 함께 낸다(`give_road_lamp`).
        let carried = if self.keeps_story() {
            self.world.knots.glow(self.world.inv.glowbugs)
        } else {
            0
        };
        let have = self.profile.count(crate::talents::KEY_LIGHT) + carried;
        if let Some(c) = cutscene::road_lamp_ask(&self.world, i, have) {
            self.play(c);
        }
    }

    /// 나눠 줬다: 반딧불을 내고 기록에 한 단계 — 이야기는 장면 안에서 이미 들었다. 무엇이 달라졌는지 한 줄.
    fn give_road_lamp(&mut self, i: usize) {
        self.bank_glowbugs();
        let Some(stage) = crate::road_lamps::give(&mut self.profile, i) else {
            return;
        };
        self.sync_lore();
        self.world.juice.toast = Some((crate::road_lamps::toast(i, stage), 5.0));
        if self.keeps_story() {
            self.save_profile();
        }
    }

    /// 컷씬의 물음에 답했다: 맺음(E-2 "이제 어디로 갈 거야?", 0443)이면 답을 적고 맺음(`home`)이 돌던 중이면 끝낸다.
    /// 윗마을 아이의 부탁(0454)이면 보여 준 것을 적는다 — 아이의 그림이 광장에 선다. 줄에 걸린 씨앗(0464)이면 맞힌 것을 적는다.
    pub(super) fn answered(&mut self, ask: cutscene::Ask, pick: u8) {
        if let cutscene::Ask::RoadLamp(i) = ask {
            if pick == 0 {
                self.give_road_lamp(i as usize);
            }
            return;
        }
        // 줄에 걸린 씨앗(0464): 맞는 곳을 골랐으면 적는다(틀린 답은 장면 속 포포의 실마리뿐 — 씨앗은 그대로).
        if let cutscene::Ask::RopeSeed(i) = ask {
            if crate::errands::sort_seed(&mut self.profile, i as usize, pick) {
                self.sync_lore();
                if self.keeps_story() {
                    self.save_profile();
                }
            }
            return;
        }
        if ask == cutscene::Ask::KidGift {
            if crate::errands::show_kid(&mut self.profile, &self.world.adv.lore, pick) {
                self.sync_lore();
                if self.keeps_story() {
                    self.save_profile();
                }
            }
            return;
        }
        crate::endings::record_answer(&mut self.profile, pick);
        if crate::ventures::stage(&self.profile, "home") == crate::ventures::Stage::Doing {
            if let Some(home) = crate::ventures::get("home") {
                crate::ventures::finish(&mut self.profile, home);
            }
        }
        self.sync_lore();
        self.sync_village();
        if self.keeps_story() {
            self.write_profile();
        }
    }
}
