// 서 있는 장면(쉼터·마을)의 걸음: 말풍선을 넘기고, 조금 걸으며 몇 장(tools/site/shots.js의 STEPS).
//   ENTERS=<넘길 말풍선 수, 기본 6> WALKS='ArrowUp:500,ArrowLeft:300'(방향:ms — 걸을 때마다 한 장)
// 2026-12-01(v1.0.2)에 찍은 것 — 고른 장을 site/img/s_*.png로 옮긴다:
//   s_village  ENTRY='마을' WALKS='ArrowUp:500,…' 의 s1. 기록에 꾸미기 전부·등불·부탁을 더했다:
//              PROFILE_EXTRA='flag decor.1;flag decor.3;flag decor.4;flag decor.5;flag decor.6;flag decor.7;flag decor.8;count clears.Mole 4;
//              count momo_wins 3;count lamp.doto 2;count lamp.kongi 3;count lamp.clover 1;flag quest.momo.asked;flag quest.momo.found;flag quest.momo.done'
//   s_camp     ENTRY='쉼터' ENTERS=4 의 s0          s_camp3  ENTRY='마지막 쉼터' ENTERS=4 의 s0
// 싸움 장면의 스크린숏(s_meadow·s_roots·s_mobs·s_silk·s_boss·s_hall·s_doto)은 클립 녹화(tools/site/clip.js)의 칸에서 골랐다.
// 영어 페이지(site/en)는 `_en` 장을 쓴다 — 같은 줄을 LOCALES=en-US로(화면 글자가 영어). s_village_en은 WALKS='ArrowUp:500'의 s1.
// 길 지도(s_route·s_route_en)는 2026-12-01에 다시 찍지 않았다(나일이 안 나온다).
module.exports = async ({ press, hold, shot, tick }) => {
  await tick(1200);
  for (let i = 0; i < +(process.env.ENTERS || 6); i++) await press('Enter', 400);
  await shot('s0');
  const walks = (process.env.WALKS || '').split(',').filter(Boolean);
  let k = 1;
  for (const w of walks) { const [d, ms] = w.split(':'); await hold(d, +ms); await tick(400); await shot('s' + k++); }
};
