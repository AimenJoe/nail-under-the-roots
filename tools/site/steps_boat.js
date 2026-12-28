// 못의 나룻배에 탄 모습(0494 → 0496). 개발판 빌드를 tools/site/shots.js로 몬다:
//   ENTRY='M5 물가 숲: 숨은 못의 물고기 떼' STEPS=tools/site/steps_boat.js LOCALES=en-US node tools/site/shots.js <dist> <폴더>   # 둘
//   ENTRY='확인: 셋이 탄 나룻배' …                                                                                              # 셋(콩이 동행)
//   WHO=1 ENTRY='M9 걷는 이: 모닥불 곁의 짐(나루)' …        # 모닥불 곁 짐에서 걷는 이를 바꾼 뒤(1 모모 · 2 도토 · 3 콩이) 배를 몬다
//   POND=1 ENTRY='M5 물가 숲: 숨은 못의 물고기 떼' …        # 못을 저어 다니며 0.5초마다 한 장 — 상점 캐러셀 `pond`는 여기서 골랐다(h_e01)
// 타는 순간(b) · 오른쪽 달림(c)·멈춤(d) · 왼쪽 달림(e)·멈춤(f). 처음 동쪽으로 저으면 물고기 떼 장면이 뜨니 확인으로 넘긴다
// (f00~f11은 그 장면이 언제 뜨는지 — 0.1초마다, `FISH_NOTICE_R`).
module.exports = async ({ press, hold, shot, tick, key }) => {
  const who = +(process.env.WHO || 0);
  await tick(1500); for (let i = 0; i < 8; i++) await press('Enter', 350);
  if (who) {
    await hold('KeyA', 1800); await hold('KeyW', 550); await tick(200);
    await press('KeyJ', 600);
    for (let i = 0; i < who; i++) await press('ArrowRight', 250);
    await shot('r_pick'); await press('KeyJ', 800);
    for (let i = 0; i < 4; i++) await press('Enter', 350);
    await hold('KeyS', 550); await hold('KeyD', 1800); await tick(200);
  }
  await hold('KeyD', 900); await tick(200); await shot('a_before');
  await press('KeyJ', 700); await shot('b_aboard');
  await key(true, 'KeyD');
  for (let i = 0; i < 12; i++) { await tick(100); if (process.env.POND) await shot('f' + String(i).padStart(2, '0')); }
  await key(false, 'KeyD'); await tick(300);
  for (let i = 0; i < 10; i++) await press('Enter', 350);
  if (process.env.POND) {
    const row = async (keys, ms, name) => {
      for (const k of keys) await key(true, k);
      for (let t = 0; t < ms; t += 500) { await tick(500); await shot(name + String(t / 500).padStart(2, '0')); }
      for (const k of keys) await key(false, k);
    };
    await row(['KeyD', 'KeyW'], 2500, 'g_ne');
    await row(['KeyD'], 2500, 'h_e');
    await row(['KeyA'], 1500, 'i_w');
    return;
  }
  await key(true, 'KeyD'); await tick(900); await shot('c_right_moving'); await key(false, 'KeyD');
  await tick(900); await shot('d_right_still');
  await key(true, 'KeyA'); await tick(500); await shot('e_left_moving'); await key(false, 'KeyA');
  await tick(900); await shot('f_left_still');
};
