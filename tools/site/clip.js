// 공식 페이지 게임 클립(0228)의 걸음: 가짜 시계로 1/30초씩 흘리며 한 칸씩 찍는다(tools/site/shots.js의 STEPS).
// 헤드리스 녹화(recordVideo)는 도트를 뭉갰고(0155) 실시간 찍기는 칸이 고르지 않다 — 이렇게 하면 30fps 고른 무손실 칸이 나온다.
//
// 1) 찍기 전용 빌드(`clip` 기능): 피해를 끄고, 자동 조종(`src/autopilot.rs`)이 월드를 보고 싸운다(0228 덧붙임). 손은 놓는다.
//      cargo build --release --target wasm32-unknown-unknown --features clip
//    dist/를 복사해 wasm만 바꿔 넣고 그 폴더를 shots.js의 <dist>로 준다(dist/의 개발판 wasm은 건드리지 않는다).
// 2) 장면마다 하나씩:
//      ENTRY='넓은 방' SECS=7 CLIP_OUT=<칸 폴더> STEPS=tools/site/clip.js [LOCALES=en-US] [PRE_ESC=1] node tools/site/shots.js <clip dist> <임시 폴더>
//    PRE_ESC=1은 보스 만남 컷씬을 넘긴다(Esc를 **길게** — 짧게 누르면 안 넘어간다). SKIP=<초>는 그동안 0.4초마다 Enter(말풍선).
//    같은 줄도 실행마다 방·지대가 다르게 나온다(한국어판과 영어판의 칸이 다르다) — 언어마다 칸을 보고 구간을 고른다.
// 3) 고른 칸을 r_0000.png…로 이어 붙여 H.264로 — crf 16·tune animation이면 3배 확대 도트가 원본과 거의 같다:
//      ffmpeg -framerate 30 -i r_%04d.png -c:v libx264 -preset slow -tune animation -crf 16 -pix_fmt yuv420p -movflags +faststart site/img/play.mp4
//    첫 칸은 site/img/play_poster.png로(영어판은 play_en.mp4·play_en_poster.png).
//
// 2026-12-01(v1.0.2, 새 나일)의 클립 — 줄 · 찍은 초 · 쓴 칸(한국어 / 영어):
//   '보스 2단계: 대장' 8        0~104 / 0~104        '넓은 방' 7             20~124 / 20~124
//   '넓은 방: 모모' 7           0~104 / 0~104        '넓은 방: 도토' 7        0~94 / 0~104
//   '실타래 굴: 뿌리' 14        318~404 / 0~104      '모모 세 번째' 8 PRE_ESC  50~154 / 50~154
// 스크린숏으로 고른 칸(한국어): s_meadow '튜토리얼 보스' 45 · s_roots '실타래 굴: 뿌리' 362 · s_mobs '새 졸개 다섯' 135 ·
//   s_silk '실타래 굴: 흰 실' 120 · s_boss '콩이'(PRE_ESC) 48 · s_hall '넓은 방: 모모' 120 · s_doto '넓은 방: 도토' 75
// 영어(LOCALES=en-US, `s_*_en.png`): meadow 45 · roots '실타래 굴: 뿌리' 30 · mobs 135 · silk 30 · boss 48 · hall '넓은 방: 모모' 120 · doto 75
//   (모모·도토 넓은 방은 첫 실행이 어두운 심층으로 나와 한 번 더 찍었다 — 한국어판과 같은 풀밭으로)
const path = require('path');
module.exports = async ({ tick, pg, key }) => {
  const N = Math.round(+(process.env.SECS || 6) * 30), skip = +(process.env.SKIP || 0);
  const out = process.env.CLIP_OUT;
  if (!out) throw new Error('CLIP_OUT=<칸을 둘 폴더>가 필요하다');
  require('fs').mkdirSync(out, { recursive: true });
  if (process.env.PRE_ESC) { await tick(300); await key(true, 'Escape'); await tick(1600); await key(false, 'Escape'); await tick(600); }
  let acc = 0;
  for (let n = 0; n < N; n++) {
    if (n / 30 < skip && n % 12 === 0) await key(true, 'Enter');
    if (n / 30 < skip && n % 12 === 2) await key(false, 'Enter');
    const next = Math.round((n + 1) * 1000 / 30); await tick(next - acc); acc = next;
    await new Promise((r) => setTimeout(r, 40));              // 그린 프레임이 화면에 올라온 뒤에
    await pg.screenshot({ path: path.join(out, `f_${String(n).padStart(4, '0')}.png`) });
  }
};
