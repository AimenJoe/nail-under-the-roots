# 0409. 수관 마을의 주인 까치 내외 — 꼭대기와 싸움(G-a1)

- 날짜: 2026-12-14
- 상태: 정했다(0331 — Claude가 명세·시험·스크린숏으로 정하고 보고한다). 2장 → `release/v1.1`.
- 번호: `release/v1.0`의 마지막이 0405, `release/v1.1`의 마지막이 0408이라 0409.

## 사장 말
> 지금은, 챕터2 나머지 항목들 개발하자.

명세는 `docs/chapter-2/regions.md` 수관 마을 "주인 — 까치 내외 마리와 모리"(체력 28 + 28, 싸움터 24×14 — 둘레가 다 벼랑, 가운데 둥지는 벽 · 내리꽂기 띠 둘이 번갈아, 받아치면 그 까치가 1.5초 바닥에서 버둥 · 잡동사니 떨구기 X 원 넷, 떨어진 것은 4초 걸림돌 · 날개로 밀기 원판, 가운데에 붙어 있으면 덜 밀린다 · 둘이 함께 엇갈리는 띠 둘 · 떨어지면 다치지 않고, 그동안 까치는 쉰다(체력은 안 찬다) · 하나가 물러나면 남은 하나가 깨어나 떨구는 것이 는다 · 둘 다 물러나면 포포의 흥정 C-5), 대사는 `docs/chapter-2/script.md` C-4·C-5. 그림은 받은 `mari.png`·`mori.png`(2026-12-14 옮김)를 쓴다.

이 조각(G-a1)은 **싸움과 꼭대기 지도**다. 사건 `magpie`(장면 C-4·흥정 C-5·기록), 풀린 뒤, 장신구 "까치 고리"는 다음 조각.

## 만든 것
| 무엇 | 어떻게 | 어디 |
|---|---|---|
| 까치 둘 | `Kind::Mari`·`Kind::Mori`, 행동 `Behavior::Magpie`(체력 28, 반지름 9, 나는 몸 — `flying()`이라 솟구치기·바닥 함정은 안 닿는다). 모리는 마리와 같은 수치, 그림 줄만 다르다 | `species.rs` · `enemy/mod.rs` |
| 한 마리의 손 | `magpie_next`가 네 박자를 돈다: 내리꽂기(돌진 띠) · 잡동사니(나르기 칸 `MAGPIE_CARRY_TIME` 뒤 `Event::Branches`) · 내리꽂기 · 날갯바람(가까우면 원판 예고 `MAGPIE_PUSH_WINDUP` 뒤 `Event::Push`). 걸을 때는 둥지 둘레를 맴돈다(`sp.keep` 거리, 모리는 거꾸로 돈다 `orbit_sign`) | `enemy/boss.rs` |
| 받아치기 | 내리꽂기(채비·돌진)를 받아치면 `State::Down`으로 `MAGPIE_FLOP` 1.5초 — 바닥에서 버둥(날지 않으니 친다) | `Enemy::on_parried` |
| 둘 사이 | 내리꽂기는 번갈아(하나가 겨누거나 꽂는 동안 다른 하나는 차례를 미룬다 — 말벌 `wasp_turns`와 같은 꼴). 넷째 내리꽂기마다(`MAGPIE_TOGETHER_EVERY`) 둘이 함께 겨눈다 — 둘 다 플레이어를 보고 띠 둘이 엇갈린다, 그 뒤 둘 다 `MAGPIE_TOGETHER_REST` 쉰다(빈틈). 하나가 물러나면 남은 하나가 `rouse_alone`(빨라지고 잡동사니 넷 → 여섯), 둘 다 물러나면 `Fact::KeeperCalm` | `world/magpie.rs magpie_turns`·`magpie_rouse` |
| 잡동사니 | 황새의 가지와 같은 `Yard::branches`로 떨어진다(X 원 예고 그대로) — 플레이어 발밑 하나 + 둘레 `MAGPIE_JUNK_SPREAD`에 셋(허공 위엔 안 떨군다). 땅에 닿으면 `MAGPIE_JUNK_KEEP` 4초 걸림돌(걷는 몸을 밀어낸다), 사라지기 1초 전부터 깜빡 | `wild::Branch::junk` · `world/magpie.rs drop_junk`·`junk_block` |
| 날갯바람 | 원판(`MAGPIE_PUSH_R`) 안의 걷는 플레이어를 **둥지에서 바깥으로** `MAGPIE_PUSH_SPEED`로 `MAGPIE_PUSH_TIME` 민다(약 38px) — 다치지 않는다. 둥지 곁에 붙어 있으면 바깥 끝까지 멀어 안 떨어지고, 가장자리에선 허공으로 밀려 떨어진다 | `world/magpie.rs magpie_push`·`magpie_shove` |
| 꼭대기 지도 | `wild::TOP`(수관 ④, 32×22) — 둘레가 다 허공, 가운데 둥지 벽 3×2(`&`), 양옆 까치 자리 `!` 둘(서 = 마리, 동 = 모리), 남서 끝 줄사다리 끝 `v`. 층 표 `LAYERS`에 꼭대기(`fall: None`) | `wild.rs` |
| 떨어지면 | 꼭대기의 허공은 밑동으로 떨어지지 않는다(`fall: None`) — 오른 자리로 되돌아오고, 까치는 제자리로 가 `MAGPIE_FALL_REST` 2.5초 쉰다(체력 그대로), 잡동사니는 치운다 | `world/canopy.rs start_air_fall` · `magpie_fall` |
| 오르는 길 | 가지 층 줄기 동쪽(`^`)의 줄사다리 — `knots`가 끝나야 내려온다(`World::top_ladder_down`). 그 전엔 걷어 올려진 그림(끝이 머리 위에 똬리)이고 길목을 밟아도 오르지 않는다 | `world/wild.rs way_trigger` · `render/canopy.rs draw_top_ladder` |
| 그림 | 까치 칸: 맴돌기 = 걷기 칸, 채비 = 웅크림, 내리꽂기 = 치기, 버둥 = 주저앉음 칸을 흔든다, 날갯바람 `MAGPIE_GUST`, 나르기 `MAGPIE_CARRY`. 잡동사니(병뚜껑·쇠고리·굽은 철사·단추)는 코드 대역 `draw_junk`. 둥지는 받은 둥지 그림(4-1, 45×32 — 벽 3×2를 덮는다), 줄사다리는 코드 대역. 날갯바람 원판 반지름 `MAGPIE_PUSH_R` | `render/actors.rs` · `render/wild.rs` · `render/canopy.rs` · `render/fx.rs` |
| 막대 | 까치 내외가 깨어 있으면 이름은 "마리와 모리", 막대 둘(서 = 마리) — 물러난 쪽은 빈 막대. 반 자리 눈금은 없다(반이 아니라 짝이 물러날 때 깨어난다) | `render/hud.rs draw_boss_bar` |
| 개발 줄 | "M6 꼭대기: 까치 내외(시험대)" — 셋을 묶은 기록으로 꼭대기 남쪽에서, 싸움만 | `scenario.rs` |
| 글 | 열한 언어 `name_mari`·`name_mori`·`name_magpies`. 일본어·간체·번체 폰트 다시 만듦 | `src/i18n` · `assets/fonts/NailCJK-*` |

## 정한 것과 까닭
- **꼭대기엔 줄사다리로 오른다**(`maps.md` "꼭대기는 새 바구니로만"과 다르다): 명세의 "떨어지면 다시 오른다"가 걸어 오르는 길을 전제하고, 하미의 말("나무는 다들 타지만 짐과 못 타는 이는 바구니")에서 바구니는 짐과 오르지 못하는 이의 것이다. 그래서 "바구니로만"은 꼭대기의 **전망·정원**(새 승강대 `lift`가 지어져야 보이는 것)으로 읽고, 싸움터에 오르는 길은 Naïl이 탈 줄사다리로 했다. `knots`(연결 자리 셋)가 끝나야 내려온다 — 줄을 다 묶어 둔 뒤라야 위로 갈 길이 선다.
- **떨어지면 그 자리에서 되돌아온다**(명세 "10초 사다리"와 다르다): 꼭대기에서 밑동까지 떨어지면 줄기 속·가지 층을 다시 지나 올라와야 해서 한 번 실수가 몇 분이 된다. 대신 오른 자리(사다리 끝)로 바로 돌아오고, 까치가 쉬는 2.5초가 "그동안 까치는 쉰다"를 맡는다. 체력은 안 찬다는 명세는 그대로.
- **날개로 밀기는 둥지에서 바깥으로**: 명세의 "가운데에 붙어 있으면 덜 밀린다"를 "가운데가 답"으로 읽었다 — 미는 쪽이 까치에서가 아니라 둥지에서 바깥이면, 둥지 곁은 바깥 끝까지 멀어 떨어지지 않고 가장자리에서 맞으면 허공으로 간다. 피해는 없다(떨어지는 것이 대가).
- **잡동사니는 황새의 가지 틀을 빌린다**: X 원 예고·떨어지는 그림·사라지기 깜빡이 이미 있다. 다른 점은 바람막이가 아니라 걸림돌이라는 것과 남는 시간(`Branch::keep`)뿐.
- **함께는 "넷째마다"**: 번갈아 셋을 보여 둔 뒤 넷째에 둘이 함께 오면 "이번엔 둘이다"가 읽힌다. 함께 친 뒤 둘 다 오래 쉬는 빈틈이 보상.
- **깨어나기는 반이 아니라 짝이 물러날 때**: 명세 "하나가 물러나면 남은 하나가 화가 나". 그래서 까치는 반 아래 자동 깨어나기를 뺐고 막대에도 반 눈금이 없다.

## 다르게 한 것
- 위 둘(오르는 길·떨어진 뒤).
- 둥지 벽은 명세 그림의 크기 대신 받은 둥지 그림이 덮는 3×2칸으로 줄였다 — 6×3이면 둥지 그림 둘레로 맨 벽이 드러난다.

## 남은 것(다음 조각)
- 사건 `magpie`: `ventures.rs`(수관, `knots` 뒤, 끝 = `KeeperCalm`), `lore::keeper_at(CANOPY)`(`knots` 전엔 없음 → 그 뒤 단계대로), `record_keeper_near`의 수관 갈래, C-4 장면(이름 카드 `name_magpies`)·C-5 흥정, 열한 언어. 지금은 기록이 없으면 `keeper_at`이 싸움으로 읽어(`_ => Fighting`) 시험대만 쓴다.
- 풀린 뒤, 장신구 "까치 고리"(황새·다루도 장신구 없이 냈다 — 셋째 칸과 함께), 승강대 `lift`(T4).

## 받을 그림(명진 — 나노바나나)
지금은 코드 대역이다. 그림이 오면 `canopy_ai.py`에 칸을 더해 갈아 끼운다.
- **꼭대기 큰 둥지** (선택): "Top-down 3/4 view pixel art game sprite, a large magpie nest crowning a giant tree, woven from twigs with bits of shiny junk (bottle caps, a brass ring, bent wire, a blue button) worked into the rim, about 96×56 px, soft warm daylight from upper left, clean dark outline, transparent background, cute cozy style matching a woodland roguelite" — 지금의 4-1 둥지(45×32)로도 읽히면 받지 않아도 된다.
- **잡동사니 넷**: "Pixel art item sheet, four tiny shiny trinkets a magpie hoards, each about 12×10 px, top-down 3/4 view: a red bottle cap, a brass ring, a piece of bent silver wire, a round blue button; clean dark outline, transparent background, one row, evenly spaced".
- **줄사다리**: "Pixel art game tile pieces, a rope ladder hanging down a giant tree trunk, top-down 3/4 view, two twisted rope rails and wooden rungs, top piece / repeating middle piece / bottom piece, 16 px wide, plus a coiled-up variant (ladder pulled up), clean dark outline, transparent background".

## 되돌릴 자리
- 수치: `tuning.rs` `MAGPIE_*`(버둥 1.5 · 나르기 0.45 · 잡동사니 4/6 · 남음 4 · 날갯바람 원판 40·가까움 48·빠르기 120·시간 0.32 · 차례 틈 0.8 · 함께 4번째 · 함께 뒤 쉼 1.6 · 떨어진 뒤 쉼 2.5), `species.rs` `MARI`.
- 떨어진 뒤: `wild::LAYERS`의 꼭대기 줄 `fall`(밑동 잎 더미로 보내려면 `Some((CANOPY_ROOT, '8'))`) + `magpie_fall`.
- 오르는 길: `World::top_ladder_down`, 지도의 `^`/`v`.

## 확인
- `cargo test` — `magpies_stand_on_both_sides_of_the_nest` · `magpies_take_turns_and_dive_together`(40초 동안 둘이 겨누면 늘 "함께", 함께가 한 번은 있고 둘 다 혼자서도 꽂았다) · `parried_magpie_flops_on_the_ground` · `one_magpie_spent_rouses_the_other_and_both_end_the_fight` · `magpie_wing_pushes_away_from_the_nest`(다치지 않는다) · `magpie_junk_blocks_for_a_while` · `falling_off_the_top_rests_the_magpies` · `top_ladder_waits_for_the_knots`.
