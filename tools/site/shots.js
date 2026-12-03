// 공식 페이지 스크린숏·클립을 찍는 몰이꾼(0069·0228 → 2026-12-01 다시 씀). 마을 화면 기준선 도구(tools/test/village_shots.js, 0307)와
// 같은 틀이다: 가짜 시계를 페이지를 열기 전에 멈추고, 받는 중인 요청·소리 풀기가 끝난 뒤에 한 프레임씩 흘리고, 키는 페이지 안에서 쏜다.
// 예전 shots.js·clip.js는 개발 메뉴의 **번호**로 줄을 골라 목록이 바뀔 때마다 어긋났고(묶음 탭이 생긴 뒤로는 아예 못 갔다),
// clip.js의 시계 걸기로는 월드가 검게 찍혔다(HUD만 보임) — 줄은 **이름**으로 찾고 시계는 이 틀로 건다.
//
//   cargo build --release --target wasm32-unknown-unknown && python3 tools/web/assemble.py dist local dev
//   ENTRY='<개발 줄 이름>' STEPS=<걸음 파일> [LOCALES=ko-KR,en-US] [PROFILE_EXTRA='flag a;count b 1'] [PORT=8131] \
//     node tools/site/shots.js <dist> <저장 폴더>
// 걸음 파일은 `module.exports = async ({ press, hold, shot, tick, key, pg }) => {…}` — 서 있는 장면은 tools/site/steps_still.js,
// 클립(자동 조종 빌드에서 30fps로 한 칸씩)은 tools/site/clip.js. 2026-12-01에 찍은 장면 목록은 그 두 파일 머리에 있다.
// 걸음 파일이 `module.exports.setup = async ({ pg, ctx }) => {…}`도 내면 페이지를 열기 전에 부른다. BROWSER_ARGS=<쉼표로 나눈 크롬 인자>.
// 한 번에 하나씩 돌린다(여럿이면 swiftshader가 서로 느려진다 — 가짜 시계라 결과는 같지만 오래 걸린다).
// 기록은 개발 판(sandbox)이라 슬롯에 쓰지 않는다. VERBOSE=1이면 로딩 프레임 수를 찍는다.
const { chromium } = require('playwright');
const http = require('http');
const fs = require('fs');
const path = require('path');

const DIST = path.resolve(process.argv[2] || 'dist');
const OUT = path.resolve(process.argv[3] || 'village-shots');
const LOCALES = (process.env.LOCALES || 'ko-KR').split(',');
const PORT = +(process.env.PORT || 8131);
const START_MS = 30000;
// 개발 목록의 어느 줄에서 시작하나: 기본은 "마을"(아래 기록으로). 확인용 줄(기록을 스스로 꾸민다)도 이름으로 고를 수 있다.
const ENTRY = process.env.ENTRY || '확인: 사자마자 마을에';
const MIME = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.wasm': 'application/wasm', '.png': 'image/png',
  '.ttf': 'font/ttf', '.mp3': 'audio/mpeg', '.ogg': 'audio/ogg', '.txt': 'text/plain; charset=utf-8', '.md': 'text/markdown',
  '.webmanifest': 'application/manifest+json' };

// 이웃이 다 돌아왔고(반쪽 엔딩), 부탁 둘을 들어줬고, 등불은 이웃마다 다른 단계, 텃밭은 다 자란 칸·자라는 칸·빈 칸, 화단 꽃 넷.
// PROFILE_ONLY='flag a;count b 1'이면 아래 기록 대신 그것만 쓴다(마을이 자라는 단계를 찍을 때 — tools/store/trailer.py).
const PROFILE = process.env.PROFILE_ONLY !== undefined
  ? ['nail-profile 1'].concat(process.env.PROFILE_ONLY.split(';').filter(Boolean)).concat(['']).join('\n')
  : ['nail-profile 1',
  'flag tutorial', 'flag bori', 'flag line.village_intro', 'flag momo', 'flag doto_memory', 'flag kongi', 'flag clover',
  'flag half_ending', 'flag line.halmae_arrive',
  'flag quest.popo.asked', 'flag quest.popo.found', 'flag quest.popo.done',
  'flag quest.bori.asked', 'flag quest.bori.found', 'flag quest.bori.done',
  'flag decor.0', 'flag decor.2', 'flag decor.9',   // 꽃밭·통나무 의자·돌 우물(9 = village::EXTRA_FIRST — 위에 맡긴 반딧불이 뜬다)
  'count glowbugs_banked 450', 'count village_seeds 50', 'count pack.berry 1',
  'count lamp.popo 3', 'count lamp.bori 2', 'count lamp.momo 1',
  'count plot.0.crop 6', 'count plot.0.age 2', 'count plot.1.crop 2', 'count plot.1.age 1',
  'count garden.flowers 4', 'count garden.spot.0 1', 'count garden.spot.1 3', 'count garden.spot.2 4', 'count garden.spot.3 7',
  'count garden.berries 1'].concat((process.env.PROFILE_EXTRA || '').split(';').filter(Boolean)).concat(['']).join('\n');

// 개발 목록에서 시작할 줄(ENTRY)의 자리: [묶음 번호, 묶음 안 자리](src/scenario.rs — smoke.js와 같은 읽기).
const VILLAGE = (() => {
  const src = fs.readFileSync(path.join(__dirname, '..', '..', 'src', 'scenario.rs'), 'utf8');
  const all = src.slice(src.indexOf('pub const ALL'), src.indexOf('];', src.indexOf('pub const ALL')));
  const cats = [...all.matchAll(/Cat::(\w+)/g)].map((m) => m[1]);
  const seen = {};
  for (const m of src.slice(src.indexOf('pub const LIST')).matchAll(/cat: Cat::(\w+),\s*name: "(.*?)"/g)) {
    const c = cats.indexOf(m[1]); seen[c] = seen[c] || 0;
    if (m[2] === ENTRY) return [c, seen[c]];
    seen[c]++;
  }
  throw new Error(`개발 목록에 "${ENTRY}"이 없다`);
})();

function serve() {
  return new Promise((resolve) => {
    const srv = http.createServer((req, res) => {
      let p = decodeURIComponent(req.url.split('?')[0]);
      if (p.endsWith('/')) p += 'index.html';
      const file = path.join(DIST, p);
      if (!file.startsWith(DIST) || !fs.existsSync(file) || fs.statSync(file).isDirectory()) { res.writeHead(404); res.end(); return; }
      res.writeHead(200, { 'Content-Type': MIME[path.extname(file)] || 'application/octet-stream', 'Content-Length': fs.statSync(file).size });
      fs.createReadStream(file).pipe(res);
    });
    srv.listen(PORT, '127.0.0.1', () => resolve(srv));
  });
}

async function run() {
  fs.mkdirSync(OUT, { recursive: true });
  const srv = await serve();
  for (const locale of LOCALES) {
    // 언어마다 브라우저를 새로 띄운다(앞 언어의 상태가 남지 않게).
    const browser = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist',
      ...(process.env.BROWSER_ARGS || '').split(',').filter(Boolean)] });
    const lang = locale.slice(0, 2);
    const ctx = await browser.newContext({ viewport: { width: +(process.env.SHOT_W || 960), height: +(process.env.SHOT_H || 540) }, locale, deviceScaleFactor: +(process.env.SHOT_DPR || 1),
      // 터치 기기 흉내(SHOT_TOUCH=1): 굵은 포인터라 게임이 터치 버튼을 그린다.
      ...(process.env.SHOT_TOUCH ? { hasTouch: true, isMobile: true } : {}) });
    await ctx.addInitScript((p) => { try { localStorage.clear(); localStorage.setItem('nail.profile', p); } catch (e) {} }, PROFILE);
    await ctx.addInitScript(() => {
      // 풀고 있는 소리 수를 센다(기준선 도구가 "다 끝났나"를 보려고).
      window.__nailDecoding = 0;
      const AC = window.AudioContext || window.webkitAudioContext;
      if (!AC) return;
      const orig = AC.prototype.decodeAudioData;
      AC.prototype.decodeAudioData = function (buf, ok, err) {
        window.__nailDecoding++;
        let open = true;
        const done = () => { if (open) { open = false; window.__nailDecoding--; } };
        const p = orig.call(this, buf, (b) => { done(); if (ok) ok(b); }, (e) => { done(); if (err) err(e); });
        if (p && p.then) p.then(done, done);
        return p;
      };
    });
    const pg = await ctx.newPage();
    const steps = require(path.resolve(process.env.STEPS));
    if (steps.setup) await steps.setup({ pg, ctx });      // 페이지를 열기 전에 할 일(응답 바꿔치기 등 — tools/store/trailer_capture.js)
    const errors = [];
    // 알려진 잡음(smoke.js KNOWN_NOISE와 같다): 번들의 quad_net 플러그인.
    pg.on('pageerror', (e) => { if (!/register_plugin is not defined/.test(String(e))) errors.push(String(e)); });
    let inflight = 0;                                         // 받는 중인 요청 수
    pg.on('request', () => { inflight++; });
    pg.on('requestfinished', () => { inflight--; });
    pg.on('requestfailed', () => { inflight--; });
    // 시계는 페이지를 열기 전에 걸고 **바로 멈춘다**. `clock.install`만으로는 시계가 멈추지 않는다 — 실제 시간과 함께 계속 흐르고
    // `runFor`가 그 위에 더할 뿐이다(Playwright 1.63에서 잼: install 뒤 실제 0.5초 = 가짜 0.5초, `pauseAt` 뒤에는 0).
    // 그래서 같은 빌드를 두 번 찍으면 스크립트가 걸린 실제 시간만큼 게임 시각이 달랐다(입자·몸짓·걷는 거리까지).
    // `pauseAt` 뒤로는 `runFor`로 흘린 만큼만 흐른다. 게임이 뜬 뒤에 걸면 시각이 한 번 뛰어 게임 장면이 검게 찍힌다 — 열기 전에.
    const T0 = new Date('2026-01-01T12:00:00Z');
    await pg.clock.install({ time: T0 });
    await pg.clock.pauseAt(new Date(T0.getTime() + 1000));
    let now = 0;                                              // 가짜 시계가 흐른 ms
    const tick = async (ms) => { await pg.clock.runFor(ms); now += ms; };
    await pg.goto(`http://127.0.0.1:${PORT}/`, { waitUntil: 'load' });
    // 안전 영역 흉내(0325): SAFE=왼,위,오른,아래(CSS px). 데스크톱 Chromium의 env(safe-area-inset-*)는 0이라
    // web/nail-host.js의 숨긴 요소(#nail-safe) padding을 덮는다 — 게임이 읽는 값은 같은 곳에서 온다.
    if (process.env.SAFE) {
      const [l, t, r, b] = process.env.SAFE.split(',').map(Number);
      await pg.evaluate(([l, t, r, b]) => {
        const e = document.getElementById('nail-safe');
        if (e) { e.style.padding = `${t}px ${r}px ${b}px ${l}px`; window.dispatchEvent(new Event('resize')); }
      }, [l, t, r, b]);
    }
    // 게임의 시각은 "wasm이 시작한 때부터"다(macroquad get_time = now − start_time). wasm을 받고 컴파일하는 데는 실제 시간이 들어
    // 실행마다 다르니, **wasm이 시작할 때까지 가짜 시계를 흘리지 않는다**(시작 시각 = 가짜 0). 그 뒤 에셋 읽기는 프레임이 돌아야 하고
    // 몇 프레임이 걸릴지 실행마다 다르다: 한 프레임씩 흘리며 첫 그림을 기다린 뒤 가짜 시각을 정한 값(START_MS)까지 맞춘다 —
    // 그때는 인트로(8.3초)가 저절로 끝나 타이틀이고, 그 뒤의 모든 시각이 실행마다 같다.
    await pg.waitForFunction(() => typeof wasm_exports !== 'undefined' && !!wasm_exports, null, { timeout: 60000 });
    // **한 프레임을 흘리기 전에 받는 중인 것이 다 올 때까지 기다린다**(실제 시간): 게임은 프레임마다 "다 왔나"를 보고 다음 것을 읽으니,
    // 받는 데 걸린 실제 시간이 프레임 수로 새면 게임이 시작한 프레임이 실행마다 달라진다(기계가 바쁠 때 화면이 통째로 다른 갈래로 나왔다).
    // 다 온 뒤에 한 프레임씩이면 프레임 수는 읽을 것의 수로 정해진다.
    // 소리 풀기(decodeAudioData)도 실제 시간으로 끝나는 일이라 같이 기다린다(요청은 끝났어도 풀기가 남아 있다).
    const idle = async () => {
      let quiet = 0;
      for (let i = 0; i < 600 && quiet < 3; i++) {
        await new Promise((r) => setTimeout(r, 8));
        const busy = inflight !== 0 || (await pg.evaluate(() => window.__nailDecoding || 0)) !== 0;
        quiet = busy ? 0 : quiet + 1;
      }
    };
    const settle = async (frames) => { for (let i = 0; i < frames; i++) { await idle(); await tick(16); } };
    let loadFrames = 0;
    for (; loadFrames < 3000; loadFrames++) {
      await idle(); await tick(16);
      if (await pg.evaluate(() => document.getElementById('loading').classList.contains('done'))) break;
    }
    await settle(80);                                         // 첫 그림 뒤에 읽기 시작하는 것(타이틀 곡 등)
    if (process.env.VERBOSE) console.log(`${lang}: 로딩 ${loadFrames}프레임`);
    if (now > START_MS - 10000) throw new Error(`로딩이 너무 길었다(가짜 ${now}ms) — START_MS를 늘린다`);
    await tick(START_MS - now); await pg.focus('#glcanvas');
    // 키는 브라우저의 입력 길(CDP → 브라우저 → 합성 스레드 → 메인 스레드)로 넣지 않고 **페이지 안에서 바로** 쏜다:
    // 그 길은 `runFor`(메인 스레드로 곧장 가는 evaluate)와 순서가 보장되지 않아, 기계가 바쁘면 키가 한두 프레임 늦게 닿았다
    // (걷다 멈춘 자리가 달라지고 그 뒤 화면이 통째로 갈렸다). web/nail-host.js가 창의 keydown·keyup을 받아 게임에 넘긴다.
    const key = async (down, k) => {
      await pg.evaluate(([type, code]) => {
        window.dispatchEvent(new KeyboardEvent(type, { code, key: code, bubbles: true, cancelable: true }));
      }, [down ? 'keydown' : 'keyup', k]);
    };
    const press = async (k, ms = 300) => { await key(true, k); await tick(50); await key(false, k); await tick(ms); };
    const hold = async (k, ms) => { await key(true, k); await tick(ms); await key(false, k); await tick(250); };
    // 찍기 전에 실제 시간으로 잠깐: 마지막으로 그린 프레임이 화면에 올라온 뒤에 찍는다(가짜 시계와 상관없는 Node 쪽 기다림).
    const shot = async (tag) => { await new Promise((r) => setTimeout(r, 80)); await pg.screenshot({ path: path.join(OUT, `${lang}_${tag}.png`) }); };

    if (process.env.TITLE_SHOT) await shot('title');           // 타이틀 화면도 한 장(화면 비율 점검, 0325)
    await press('ArrowUp', 300); await press('Enter', 800);    // 타이틀: 위로 = 마지막 줄(개발)
    for (let i = 0; i < VILLAGE[0]; i++) await press('ArrowRight', 120);
    for (let i = 0; i < VILLAGE[1]; i++) await press('ArrowDown', 120);
    // 장면이 시작하며 읽는 것(마을의 곡·환경음)도 같은 까닭으로 실제 시간을 주며 흘린다(가짜 시간으로는 전과 같은 3초).
    await press('Enter', 100); await settle(60); await tick(3000 - 100 - 60 * 16);
    // 확인용 줄은 들어설 때의 한마디를 다 들은 기록이라 대화가 없다(src/scenario.rs `hear_village_lines`) — 넘길 것 없이 바로 찍는다.
    await tick(1000);
    await steps({ press, hold, shot, tick, key, pg });
    if (errors.length) { console.error(`${lang}: 페이지 에러 ${JSON.stringify(errors)}`); process.exitCode = 1; }
    console.log(`${lang}: ${ENTRY} → ${OUT}`);
    await ctx.close();
    await browser.close();
  }
  srv.close();
}
run();
