// 공식 페이지 땅 위 구역(#field)의 지역 다섯 장(지도·함께 치기·나룻배·주인 넉 장은 steps_atlas.js 머리말)(s_hill·s_water·s_canopy·s_garden·s_ridge + `_en`)을 찍는 걸음(tools/site/shots.js의 STEPS).
//   FIELD=<아래 이름> ENTRY='<줄 이름>' LOCALES=ko-KR,en-US STEPS=tools/site/steps_field.js node tools/site/shots.js dist <폴더>
// 2026-12-22에 찍은 것 — 고른 장을 site/img로 옮긴다:
//   hill    'M4 사라진 발자국' 의 4      water   'M5 물가 숲: 나룻배 몰기' 의 0      canopy  'M6 다투는 마을 뒤' 의 5
//   garden  'M7 잊힌 정원: 볕 드는 뜰' 의 1 (가림막은 한 번만 친다 — 두 번 치면 도로 펴진다)      ridge   'M8 바람 너머: 여행자 셋의 짐' 의 3
const around = async ({ press, hold, shot, tick }) => {
  await tick(1500); await shot('0');
  for (let i = 0; i < 8; i++) await press('Enter', 350);
  await shot('1');
  let k = 2;
  for (const [key, ms] of [['KeyD', 700], ['KeyW', 700], ['KeyA', 900], ['KeyS', 700]]) { await hold(key, ms); await tick(300); await shot(String(k++)); }
};
const STEPS = {
  hill: around,
  canopy: around,
  water: async ({ press, hold, shot, tick }) => {
    await tick(1500); for (let i = 0; i < 8; i++) await press('Enter', 350);
    await hold('KeyD', 900); await tick(200); await press('KeyJ', 700); await shot('0');
  },
  garden: async ({ press, hold, shot, tick }) => {
    await tick(1500); for (let i = 0; i < 8; i++) await press('Enter', 350);
    await hold('KeyD', 700); await tick(200); await hold('KeyW', 700); await tick(200);
    await press('KeyJ', 500); await shot('0');
    await hold('KeyS', 350); await hold('KeyA', 250); await tick(4500); await shot('1');
  },
  ridge: async ({ press, hold, shot, tick }) => {
    await tick(1500); for (let i = 0; i < 4; i++) await press('Enter', 350);
    await shot('0');
    for (let i = 1; i < 4; i++) { await hold('KeyD', 700); await shot(String(i)); }
  },
};
module.exports = STEPS[process.env.FIELD || 'hill'];
