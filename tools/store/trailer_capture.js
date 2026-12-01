// 상점 영상 한 장면 찍기(그림 + 소리 기록) — tools/site/shots.js의 걸음 파일. 영어 화면(LOCALES=en-US), 가짜 시계로 1/30초씩.
// 소리는 녹음하지 않고 **기록한다**: 가짜 시계에서는 실제 소리가 칸과 맞지 않으므로, macroquad 오디오 플러그인(web/mq_js_bundle.js)의
// 함수를 감싸 "언제(게임 시계) 어느 소리를 어떤 크기로 냈다·바꿨다·멈췄다"와 소리 원본 바이트를 남긴다.
// tools/store/trailer.py가 이것으로 효과음을 칸에 맞춰 다시 섞는다(게임이 낸 그대로의 타격감).
// 2026-12-01: 혼자 도는 도구였던 것을 shots.js의 걸음 파일로 옮겼다 — 옛 시계 걸기(게임이 뜬 뒤 `clock.install`)로는 월드가 검게 찍혔다.
//
//   cargo build --release --target wasm32-unknown-unknown --features clip    # 피해 없음 + 자동 조종(src/autopilot.rs)
//   python3 tools/web/assemble.py <dist> local dev && cp target/wasm32-unknown-unknown/release/nail.wasm <dist>/
//   ENTRY="<개발 줄 이름>" SECS=<초> CLIP_OUT=<tr>/<장면> STEPS=tools/store/trailer_capture.js LOCALES=en-US \
//     BROWSER_ARGS=--autoplay-policy=no-user-gesture-required node tools/site/shots.js <dist> <임시 폴더>
//     PRE_ESC=1 — 보스 만남 컷씬을 뒤로 길게 눌러 건너뛴다(그동안의 칸은 찍지 않는다)
//     ENTERS=<수> — 찍기 전에 말풍선을 넘긴다(마을)
//     KEYS="ArrowLeft:0.9,-:1.5,ArrowUp:0.6" — 키:초 차례(- = 손 놓기). 정해 둔 길로 걷는다. 없으면 손을 놓는다(자동 조종)
// 나오는 것: <CLIP_OUT>/f_0000.png…(960×540), audio.json(사건 목록·칸 수·fps), bufs/<번호>.bin(소리 원본)
const fs = require('fs'), path = require('path');

// 오디오 플러그인을 감싸는 코드(`plugins`는 번들의 전역, register_plugin은 wasm을 만들기 전에 불린다).
const HOOK = `
;(function(){
  window.__alog = []; window.__abuf = {};
  var p = plugins.find(function(x){ return x.name === 'macroquad_audio'; });
  var orig = p.register_plugin;
  p.register_plugin = function(io){
    orig(io);
    var e = io.env, add = e.audio_add_buffer, play = e.audio_play_buffer, sv = e.audio_source_set_volume,
        st = e.audio_source_stop, pst = e.audio_playback_stop, psv = e.audio_playback_set_volume;
    e.audio_add_buffer = function(ptr, len){ var id = add(ptr, len); window.__abuf[id] = new Uint8Array(wasm_memory.buffer.slice(ptr, ptr + len)); return id; };
    e.audio_play_buffer = function(k, v, loop){ var pb = play(k, v, loop); window.__alog.push(['play', Date.now(), k, v, loop ? 1 : 0, pb]); return pb; };
    e.audio_source_set_volume = function(k, v){ window.__alog.push(['svol', Date.now(), k, v]); return sv(k, v); };
    e.audio_source_stop = function(k){ window.__alog.push(['stop', Date.now(), k]); return st(k); };
    e.audio_playback_stop = function(pb){ window.__alog.push(['pstop', Date.now(), pb]); return pst(pb); };
    e.audio_playback_set_volume = function(pb, v){ window.__alog.push(['pvol', Date.now(), pb, v]); return psv(pb, v); };
  };
})();
`;

module.exports = async ({ press, tick, pg, key }) => {
  const F = 30, N = Math.round(+(process.env.SECS || 6) * F), out = process.env.CLIP_OUT;
  if (!out) throw new Error('CLIP_OUT=<칸을 둘 폴더>가 필요하다');
  fs.mkdirSync(path.join(out, 'bufs'), { recursive: true });
  if (process.env.PRE_ESC) { await tick(300); await key(true, 'Escape'); await tick(1600); await key(false, 'Escape'); await tick(600); }
  for (let i = 0; i < +(process.env.ENTERS || 0); i++) await press('Enter', 400);
  const t0 = await pg.evaluate(() => Date.now());
  let held = new Set(), acc = 0;
  for (let n = 0; n < N; n++) {
    const want = new Set();
    let t = n / F;
    for (const part of (process.env.KEYS || '').split(',').filter(Boolean)) {
      const [k, d] = part.split(':'); if (t < +d) { if (k !== '-') want.add(k); break; } t -= +d;
    }
    for (const k of held) if (!want.has(k)) await key(false, k);
    for (const k of want) if (!held.has(k)) await key(true, k);
    held = want;
    const next = Math.round((n + 1) * 1000 / F); await tick(next - acc); acc = next;
    await new Promise((r) => setTimeout(r, 40));              // 그린 프레임이 화면에 올라온 뒤에
    await pg.screenshot({ path: path.join(out, `f_${String(n).padStart(4, '0')}.png`) });
  }
  for (const k of held) await key(false, k);
  const { log, bufs } = await pg.evaluate(() => {
    const bufs = {};
    for (const k of Object.keys(window.__abuf)) { let s = ''; const a = window.__abuf[k]; for (let i = 0; i < a.length; i += 0x8000) s += String.fromCharCode.apply(null, a.subarray(i, i + 0x8000)); bufs[k] = btoa(s); }
    return { log: window.__alog, bufs };
  });
  for (const [k, v] of Object.entries(bufs)) fs.writeFileSync(path.join(out, 'bufs', `${k}.bin`), Buffer.from(v, 'base64'));
  fs.writeFileSync(path.join(out, 'audio.json'), JSON.stringify({ fps: F, frames: N, t0, events: log }));
  console.log(`${process.env.ENTRY}: ${N} frames, ${log.length} audio events, ${Object.keys(bufs).length} buffers`);
};

// 페이지를 열기 전에: 번들 응답에 오디오 갈고리를 끼운다. 번들 끝의 quad_net 플러그인이 ReferenceError로 멈춰(web/README.md)
// 끝에 붙이면 돌지 않는다 — 오디오 플러그인 바로 뒤에.
module.exports.setup = async ({ pg }) => {
  await pg.route('**/mq_js_bundle.js', async (route) => {
    const r = await route.fetch();
    const s = await r.text();
    const mark = 'name:"macroquad_audio"})})(),', i = s.indexOf(mark);
    if (i < 0) throw new Error('번들에서 오디오 플러그인 자리를 못 찾았다');
    await route.fulfill({ response: r, body: s.slice(0, i + mark.length) + HOOK.trim().replace(/^;/, '').replace(/;$/, '') + ',' + s.slice(i + mark.length) });
  });
};
