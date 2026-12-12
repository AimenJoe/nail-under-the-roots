# 0387. 2차 QA 중간 셋 — 쓰러진 채 나가기 · 보스 겹침 벽 박힘 · 깨자마자 나가는 확인 키

- 날짜: 2026-12-11
- 상태: 정했다(2차 QA 결과, 사장 "응 그러자" 2026-12-11 — 1.0.x, `release/v1.0`에 PR, merge 뒤 `release/v1.1`에 합친다).

## 1. 쓰러진 채 타이틀로 나가거나 창을 닫으면 목숨이 안 깎이고 반딧불이 겹쳤다
**까닭**: `App::suspend_run`은 반딧불을 먼저 마을로 맡기고(`bank_glowbugs`, 0259) 이어하기를 적는데, `checkpoint_run`은 쓰러진 동안
적지 않는다. 그래서 이어하기에는 쓰러지기 **전** 글이 남았다 — 실뿌리는 그대로, 그 글의 반딧불은 마을에 맡긴 것과 둘이 되었다.

**정한 것**: 쓰러진 채 나가면 쓰러짐을 먼저 치른다. 확인을 눌러 다시 설 때와 같은 갈림 `flow::fall`을 쓴다.
- 실뿌리가 다 감기는 쓰러짐이면 런이 끝난다(`lose_run(false)` — 재화 맡기기·이어하기 지우기·타이틀 알림).
- 아니면 `World::settle_fall`(전환 없이 `respawn_at_save` — 실뿌리 하나·길 새로 짜기·저장 지점에서 다시 섬) 뒤에 맡기고 적는다.
  깨어나는 전환이 이미 시작된 뒤여도 전환을 걷고 한 번만 센다.
- 적을 수 있는 때는 `World::can_checkpoint` 한 곳(쉼터를 지난 런의 쉼터·굴, 살아 있을 때 — 뜻은 그대로).
- 시험 `leaving_while_fallen_pays_the_fall_first`.

## 2. 보스와 겹쳐 밀릴 때 플레이어가 벽 속에 박혔다(0381과 같은 계열)
**까닭**: `push_enemies_from_player`는 보스를 밀지 않아 플레이어 몫이 겹친 만큼 전부(몸 반지름 둘의 합까지, 모모 11 + 6)라 한 칸
가까이를 한 번에 옮기고 `resolve_circle` 한 번으로 밀었다. 실제 굴에서 1,737,600번 중 13,264번 벽 안·너머(QA).

**정한 것**: 넉백처럼 `Room::sweep_circle`로 나눠 옮긴다(적·플레이어 둘 다). 시험 `boss_overlap_push_never_puts_player_in_or_through_a_wall`
(작은 방 셋)·`boss_overlap_push_in_real_dens`(실제 굴 보스 셋 × 시드 아홉).

## 3. 다시 서려고 누른 확인 키가 깨어나자마자 공격·회피로 나갔다
**까닭**: 키보드 메뉴 확인은 공격 키(0280), 패드 확인 A는 기본 회피 버튼이다. `Player::update`는 쓰러진 동안에도 입력을 버퍼에 담고,
깨어나는 전환 동안 로직이 멈춰 버퍼가 줄지 않으며, `revive`가 버퍼를 비우지 않았다.

**정한 것**: `Player::revive`가 공격·회피·특기·먹기 버퍼와 눌러 둔 박자 타(`queued`)를 비운다. 쥬시 지렁이로 누웠다 일어날 때도
같은 함수라, 누운 동안 누른 것도 일어나자마자 나가지 않는다. 시험 `restart_press_does_not_swing_or_dodge_after_waking`.

## 되돌릴 자리
- 1: `app.rs suspend_run` 머리의 갈림 블록을 지운다(`settle_fall`·`can_checkpoint`는 남겨도 된다).
- 2: `world.rs push_enemies_from_player`의 `sweep_circle` 두 줄을 `resolve_circle`로.
- 3: `player/mod.rs revive` 끝의 다섯 줄.
