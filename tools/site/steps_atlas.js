// 공식 페이지 "포포가 그려 가는 지도" 한 장(s_atlas + `_en`)을 찍는 걸음(tools/site/shots.js의 STEPS).
//   ENTRY='M8 맺음: 다 자란 지도' LOCALES=ko-KR,en-US STEPS=tools/site/steps_atlas.js node tools/site/shots.js dist <폴더>
// 길머리 오른쪽 끝에서 오른쪽으로 걸어 지도를 펴고, 지도 위를 조금 걸은 뒤 마우스로 끌어 동쪽을 둘러본다
// (걷는 둘이 자리 이름을 가리지 않게 길머리와 초록 가장자리 사이에 세운다). 끌 때마다 한 장.
// 2026-12-30에 찍은 것 — 고른 장을 site/img/s_atlas(.png·_en.png)로 옮긴다: c3.
// 같은 날 더한 세 장: s_together = 찍기 전용 빌드(`--features clip`)에서 'T3 동행: 손 칸 가득'을
//   KEYS="-:1.2,KeyL:0.15,-:9" STEPS=tools/store/trailer_capture.js로, 칸 36 · s_keeper = 같은 빌드 'M9 꿈: 두두' 칸 128 ·
//   s_boat = 개발판 'M5 물가 숲: 숨은 못의 물고기 떼'를 POND=1 STEPS=tools/site/steps_boat.js로, h_e01.
//   영어 장(`_en`)은 상점 캐러셀의 원본 docs/epic/shots/together·stork·pond.png(같은 줄을 en-US로 찍은 것).
module.exports = async ({ press, hold, shot, tick, pg }) => {
  await tick(1500); for (let i = 0; i < 6; i++) await press('Enter', 350);
  await hold('KeyD', 1600); await tick(1200);
  for (let i = 0; i < 4; i++) await press('Enter', 350);
  await tick(600);
  await hold('KeyD', 800); await tick(300); await shot('c0');
  const drag = async (dx, dy) => {
    await pg.mouse.move(600, 300); await pg.mouse.down(); await tick(60);
    for (let i = 1; i <= 8; i++) { await pg.mouse.move(600 + dx * i / 8, 300 + dy * i / 8); await tick(40); }
    await pg.mouse.up(); await tick(300);
  };
  await drag(-150, 55); await shot('c1');
  await drag(-150, 55); await shot('c2');
  await drag(-60, 40); await shot('c3');
};
