// 웹 셸의 게임 쪽 다리(0269 R37: index.html 안에 있던 플러그인을 파일로). mq_js_bundle.js·패드 플러그인 다음에 읽고,
// 끝에서 nail.wasm을 띄운다. 플러그인 이름·버전은 Rust 쪽 `<이름>_crate_version`과 맞춘다(mq_js_bundle.js init_plugins).
// 서비스 워커(sw.js)가 미리 받는 목록에 이 파일도 있다.
(function () {
"use strict";
// 옛 주소에서 넘어온 기록 받기(0294). 옛 주소(nail-under-the-roots.netlify.app)의 넘김 페이지(web/moved/)가 그 주소의
// localStorage "nail.*"를 주소의 # 뒤에 실어 이리 보낸다 — # 뒤는 서버로 가지 않는다. 출처가 바뀌면 브라우저 저장소가
// 따로라(KB reference/web/pwa-install-fullscreen-orientation.md) 이것 없이는 기록이 사라진 것처럼 보인다.
// 이 주소에 기록(nail.profile*)이 이미 있으면 덮지 않는다. 게임이 저장소를 읽기 전(아래 load 전)에 끝나야 해서 동기로 한다.
(function () {
  var m = /^#nail-import=([A-Za-z0-9_-]*)$/.exec(location.hash);
  if (!m) return;
  try { history.replaceState(null, "", location.pathname + location.search); } catch (e) {}
  try {
    var b64 = m[1].replace(/-/g, "+").replace(/_/g, "/");
    var bin = atob(b64 + "===".slice(0, (4 - b64.length % 4) % 4));
    var bytes = new Uint8Array(bin.length);
    for (var i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
    var data = JSON.parse(new TextDecoder().decode(bytes));
    var ls = window.localStorage;
    for (var j = 0; j < ls.length; j++) {
      if (/^nail\.profile/.test(ls.key(j))) { console.log("nail-import: 이 주소에 기록이 있어 넘어온 기록을 덮지 않는다"); return; }
    }
    var n = 0;
    Object.keys(data).forEach(function (k) {
      if (/^nail\./.test(k) && typeof data[k] === "string") { ls.setItem(k, data[k]); n++; }
    });
    console.log("nail-import: " + n + "칸을 받았다");
  } catch (e) {
    console.warn("nail-import: 받지 못했다", e);
  }
})();
// 웹뷰 개발판 셸(android-web/, 0376): Android WebView는 Gamepad API에 패드를 넘기지 않아 셸(MainActivity.java)이 패드 상태를
// `NailPad.state()`로 준다 — "버튼비트 왼X 왼Y 오른X 오른Y 왼트리거 오른트리거"(표준 배치, 패드가 없으면 ""). 패드 플러그인
// (macroquad-gamepads-0.1.js)은 프레임마다 navigator.getGamepads()를 읽으니 그것만 바꿔 끼운다. 셸 밖(브라우저)에는 NailPad가 없어 그대로.
var nailShell = !!window.NailPad;
(function () {
  var bridge = window.NailPad;
  if (!bridge) return;
  var native = navigator.getGamepads ? navigator.getGamepads.bind(navigator) : function () { return []; };
  var last = null, pad = null, t0 = Date.now();
  var button = function (on, v) { return { pressed: on, touched: on, value: v }; };
  var read = function () {
    var s = "";
    try { s = String(bridge.state() || ""); } catch (e) {}
    if (s === last) return pad;
    last = s;
    if (!s) { pad = null; return pad; }
    var f = s.split(" ").map(Number), mask = f[0] | 0, buttons = [];
    for (var i = 0; i < 17; i++) {
      var on = (mask & (1 << i)) !== 0;
      buttons.push(button(on, i === 6 ? Math.max(f[5] || 0, on ? 1 : 0) : i === 7 ? Math.max(f[6] || 0, on ? 1 : 0) : on ? 1 : 0));
    }
    pad = {
      id: "NailPad (Android)", index: 0, connected: true, mapping: "standard", timestamp: Date.now() - t0,
      axes: [f[1] || 0, f[2] || 0, f[3] || 0, f[4] || 0], buttons: buttons,
      vibrationActuator: {
        type: "dual-rumble",
        playEffect: function (kind, o) {
          o = o || {};
          try { bridge.rumble(o.duration | 0, +o.strongMagnitude || 0, +o.weakMagnitude || 0); } catch (e) {}
          return Promise.resolve("complete");
        }
      }
    };
    return pad;
  };
  var shim = function () { var p = read(); return p ? [p, null, null, null] : native(); };
  try { Object.defineProperty(navigator, "getGamepads", { value: shim, configurable: true }); } catch (e) { navigator.getGamepads = shim; }
})();
// 브라우저 선호 언어 → 게임 언어(src/i18n.rs가 고른다: 가진 첫 언어, 없으면 영어).
// nail_locale(i, k): i번째 선호 언어 태그(예 "zh-Hant-TW")의 k번째 네 글자를 u32 하나로(빅엔디언). 끝이면 0. ASCII만.
miniquad_add_plugin({
  name: "nail_locale",
  version: 2,
  register_plugin: function (importObject) {
    importObject.env.nail_locale = function (i, k) {
      var langs = navigator.languages && navigator.languages.length ? navigator.languages : [navigator.language];
      var tag = String(langs[i] || "").replace(/[^A-Za-z0-9_.@-]/g, "").slice(k * 4, k * 4 + 4);
      var w = 0;
      for (var j = 0; j < 4; j++) w = (w * 256) + (j < tag.length ? tag.charCodeAt(j) : 0);
      return w >>> 0;
    };
  }
});
// 설정 저장(src/prefs.rs): 정수 칸 i ↔ localStorage "nail.pref.i". 없으면 0. 사생활 보호 모드 등에서 막히면 저장하지 않는다.
miniquad_add_plugin({
  name: "nail_prefs",
  version: 1,
  register_plugin: function (importObject) {
    importObject.env.nail_pref_get = function (i) {
      try { var v = parseInt(window.localStorage.getItem("nail.pref." + i), 10); return isNaN(v) ? 0 : (v >>> 0); } catch (e) { return 0; }
    };
    importObject.env.nail_pref_set = function (i, v) {
      try { window.localStorage.setItem("nail.pref." + i, String(v >>> 0)); } catch (e) {}
    };
  }
});
// 기록(프로필) 저장(src/profile.rs): 저장 슬롯 셋 + 마지막 슬롯 번호(0078). wasm 메모리에서 UTF-8 바이트를 직접 읽고 쓴다(wasm-bindgen 없이).
miniquad_add_plugin({
  name: "nail_save",
  version: 2,
  register_plugin: function (importObject) {
    // 칸 0 = 마지막으로 쓴 슬롯 번호, 1~3 = 저장 슬롯(src/profile.rs, 0078). 슬롯 1은 예전 한 칸 저장 열쇠 그대로.
    // 칸 4~6 = 슬롯마다 진행 중인 런(쉼터부터 이어하기, 0080).
    // 칸 7~9 = Lab 프리셋(개발판만, 0269) — 진행 기록과 따로.
    var key = function (cell) { return cell === 0 ? "nail.slot" : cell === 1 ? "nail.profile" : cell <= 3 ? "nail.profile." + cell : cell <= 6 ? "nail.run." + (cell - 3) : "nail.lab." + (cell - 6); };
    var get = function (cell) { try { return window.localStorage.getItem(key(cell)) || ""; } catch (e) { return ""; } };
    importObject.env.nail_save_len = function (cell) { return new TextEncoder().encode(get(cell)).length; };
    importObject.env.nail_save_read = function (cell, ptr, len) {
      var bytes = new TextEncoder().encode(get(cell));
      new Uint8Array(wasm_memory.buffer, ptr, len).set(bytes.subarray(0, len));
    };
    importObject.env.nail_save_write = function (cell, ptr, len) {
      var text = new TextDecoder().decode(new Uint8Array(wasm_memory.buffer, ptr, len));
      try { window.localStorage.setItem(key(cell), text); } catch (e) {}
    };
  }
});
// 로딩 화면 갱신(src/loading.rs): 준비 단계, 첫 프레임을 그림.
miniquad_add_plugin({
  name: "nail_loading",
  version: 1,
  register_plugin: function (importObject) {
    importObject.env.nail_load_step = function (done, all) { window.__nailLoading.step(done, all); };
    importObject.env.nail_load_ready = function () { window.__nailLoading.ready(); };
  }
});
// 처음 안내 글의 장치(src/input.rs): 주 포인터가 굵으면(손가락) 터치로 시작. 키·패드를 누르면 그쪽으로 바뀐다.
miniquad_add_plugin({
  name: "nail_device",
  version: 1,
  register_plugin: function (importObject) {
    importObject.env.nail_coarse_pointer = function () {
      try { return window.matchMedia("(pointer: coarse)").matches ? 1 : 0; } catch (e) { return 0; }
    };
  }
});

// 키 이름(src/input.rs `layout::char_at`, 0282): 키는 자리(e.code)로 읽고, 화면에는 지금 배열에서 그 자리에 찍힌 글자를 쓴다.
// navigator.keyboard.getLayoutMap()은 Chrome 계열만 있다(Safari·Firefox는 없음 → 0, 게임이 QWERTY 이름을 쓴다). 비동기라 미리 읽어
// 두고, 창이 포커스를 얻을 때와 몇 초마다 다시 읽는다(배열은 바뀔 수 있다). 게임은 KeyCode 값(X11 keysym — 글자·숫자·기호는
// US 글자 코드)을 넘기고, 여기서 e.code 이름으로 바꿔 찾는다. 없으면 0.
var nailLayout = null;
function readLayout() {
  try {
    if (navigator.keyboard && navigator.keyboard.getLayoutMap) {
      navigator.keyboard.getLayoutMap().then(function (m) { nailLayout = m; }).catch(function () {});
    }
  } catch (e) {}
}
readLayout();
window.addEventListener("focus", readLayout);
setInterval(readLayout, 5000);
var KEY_PUNCT = { 0x20: "Space", 0x27: "Quote", 0x2c: "Comma", 0x2d: "Minus", 0x2e: "Period", 0x2f: "Slash", 0x3b: "Semicolon",
  0x3d: "Equal", 0x5b: "BracketLeft", 0x5c: "Backslash", 0x5d: "BracketRight", 0x60: "Backquote" };
function keyCodeName(ks) {
  if (ks >= 0x41 && ks <= 0x5a) return "Key" + String.fromCharCode(ks);
  if (ks >= 0x30 && ks <= 0x39) return "Digit" + String.fromCharCode(ks);
  return KEY_PUNCT[ks] || "";
}
miniquad_add_plugin({
  name: "nail_keys",
  version: 1,
  register_plugin: function (importObject) {
    importObject.env.nail_key_label = function (ks) {
      var name = keyCodeName(ks);
      if (!nailLayout || !name) return 0;
      var c = nailLayout.get(name);
      return c ? c.codePointAt(0) : 0;
    };
  }
});

// ── PWA·화면(0269, 요구 2.4) ─────────────────────────────────────────────────────────────
// 전체 화면은 사용자가 누른 입력에서만(게임 설정 "전체 화면" → nail_fs_toggle). 캔버스가 아니라 문서 전체를 올려
// 회전 안내·로딩이 위에 보이게. 들어간 뒤 가로 잠금을 시도하고(Android Chrome), 안 되면 조용히 넘어간다(iPhone·데스크톱).
var ua = navigator.userAgent || "";
var ios = /iPhone|iPad|iPod/.test(ua) || (/Macintosh/.test(ua) && navigator.maxTouchPoints > 1);
function fsEnabled() { return !nailShell && !!(document.fullscreenEnabled || document.webkitFullscreenEnabled); }
function fsActive() { return !!(document.fullscreenElement || document.webkitFullscreenElement); }
function standalone() {
  if (nailShell) return true; // 셸은 늘 앱(전체 화면·가로 고정)이다 — 전체 화면 줄·홈 화면 안내를 내지 않는다
  try {
    return navigator.standalone === true || matchMedia("(display-mode: standalone)").matches || matchMedia("(display-mode: fullscreen)").matches;
  } catch (e) { return false; }
}
function lockLandscape() {
  try { if (screen.orientation && screen.orientation.lock) screen.orientation.lock("landscape").catch(function () {}); } catch (e) {}
}
function toggleFs() {
  var el = document.documentElement;
  try {
    if (fsActive()) {
      (document.exitFullscreen || document.webkitExitFullscreen).call(document);
    } else {
      var req = el.requestFullscreen || el.webkitRequestFullscreen;
      var p = req && req.call(el, { navigationUI: "hide" });
      if (p && p.then) p.then(lockLandscape).catch(function () {}); else lockLandscape();
    }
  } catch (e) {}
}
// 세로로 든 터치 기기: 글 없는 회전 그림(#rotate)을 띄우고 게임은 일시정지한다(nail_portrait). 한 번 누르면 이번 창에서는
// 세로로 계속한다(강제하지 않는다 — 세로에서도 작게 돈다).
var rotateOff = false;
try { rotateOff = sessionStorage.getItem("nail.rotate.off") === "1"; } catch (e) {}
function portraitBlocked() {
  if (rotateOff) return false;
  try { return matchMedia("(pointer: coarse)").matches && matchMedia("(orientation: portrait)").matches; } catch (e) { return false; }
}
function showRotate() {
  var r = document.getElementById("rotate");
  if (r) r.classList.toggle("on", portraitBlocked());
}
window.addEventListener("resize", showRotate);
window.addEventListener("orientationchange", showRotate);
document.addEventListener("DOMContentLoaded", showRotate);
showRotate();
var rot = document.getElementById("rotate");
if (rot) rot.addEventListener("click", function () {
  rotateOff = true;
  try { sessionStorage.setItem("nail.rotate.off", "1"); } catch (e) {}
  showRotate();
  var c = document.getElementById("glcanvas"); if (c) c.focus();
});
// 캔버스 크기 다시 맞추기(0298, knellroot 0187·0243을 옮김 — 사장 2026-11-19 "아이폰 가로모드 버그는 nail에도 동일하게 있네, 아예 시작시부터
// 가로모드면 아래쪽에 여백 생김", iPhone 13 Pro Max). 번들은 window.onresize 때 한 번만 캔버스의 CSS 크기를 읽어 그리기 크기를 정한다
// (miniquad js/gl.js resize). iOS Safari는 처음 그릴 때·주소창이 접힐 때·돌릴 때 그 값을 레이아웃이 끝나기 전에 주기도 해서, 그때의
// (작은) 높이가 박혀 아래가 빈 채로 남았다. 번들은 고치지 않고 크기가 바뀔 만한 일 뒤에 몇 번 더 재서, 어긋나 있으면 번들의 처리기를
// 다시 부른다(ResizeObserver는 레이아웃이 끝난 크기를 준다). 로딩 중에는 처리기가 아직 없어 넘어가므로 다 그린 순간(ready)에 다시 잰다.
(function () {
  var c = document.getElementById("glcanvas");
  if (!c) return;
  function check() {
    if (typeof window.onresize !== "function") return; // 번들이 아직 처리기를 달기 전
    var d = window.high_dpi ? (window.devicePixelRatio || 1) : 1;
    if (c.width !== Math.floor(c.clientWidth * d) || c.height !== Math.floor(c.clientHeight * d)) window.onresize();
  }
  var timers = [];
  function soon() {
    timers.forEach(clearTimeout);
    timers = [50, 150, 350, 700, 1200].map(function (ms) { return setTimeout(check, ms); });
    requestAnimationFrame(check);
  }
  window.addEventListener("resize", soon);
  window.addEventListener("orientationchange", soon);
  document.addEventListener("fullscreenchange", soon);
  document.addEventListener("webkitfullscreenchange", soon);
  if (window.visualViewport) window.visualViewport.addEventListener("resize", soon);
  if (window.ResizeObserver) new ResizeObserver(check).observe(c);
  window.nailCanvasCheck = check; // 헤드리스 시험이 부를 수 있다
  // 다 그린 순간(index.html __nailLoading.ready): 한 번 더 재고, 처음 몇 초는 1초마다(주소창이 늦게 접히는 iPhone).
  window.nailCanvasSoon = function () {
    soon();
    for (var i = 1; i <= 5; i++) setTimeout(check, i * 1000);
  };
})();
miniquad_add_plugin({
  name: "nail_web",
  version: 1,
  register_plugin: function (importObject) {
    // 비트: 1 전체 화면을 쓸 수 있다, 2 설치한 앱(독립 실행)으로 열렸다, 4 iPhone·iPad(홈 화면에 추가 안내).
    importObject.env.nail_web_flags = function () { return (fsEnabled() ? 1 : 0) | (standalone() ? 2 : 0) | (ios ? 4 : 0); };
    importObject.env.nail_fs_active = function () { return fsActive() ? 1 : 0; };
    importObject.env.nail_fs_toggle = function () { toggleFs(); };
    importObject.env.nail_portrait = function () { return portraitBlocked() ? 1 : 0; };
    importObject.env.nail_safe_inset = function (side) { return safeInset[side] || 0; };
  }
});

// 안전 영역(0325, src/safe_area.rs): 노치·홈 막대 폭. 캔버스 게임은 CSS env()를 못 쓰니 숨긴 요소의 padding으로 읽어
// CSS px 그대로 넘긴다(devicePixelRatio를 곱하지 않는다 — macroquad 논리 px가 CSS px). 돌리거나 크기가 바뀔 때 다시 읽는다.
// 시험(tools/site/shots.js SAFE=…)은 이 요소의 padding을 덮어 흉내 낸다.
var safeInset = [0, 0, 0, 0];
var safeProbe = document.createElement("div");
safeProbe.id = "nail-safe";
safeProbe.setAttribute("aria-hidden", "true");
safeProbe.style.cssText = "position:fixed;left:0;top:0;width:0;height:0;visibility:hidden;pointer-events:none;" +
  "padding:env(safe-area-inset-top) env(safe-area-inset-right) env(safe-area-inset-bottom) env(safe-area-inset-left);";
function readSafe() {
  try {
    if (!safeProbe.parentNode && document.body) document.body.appendChild(safeProbe);
    var cs = getComputedStyle(safeProbe);
    safeInset = [cs.paddingLeft, cs.paddingTop, cs.paddingRight, cs.paddingBottom].map(function (v) {
      return Math.max(0, Math.round(parseFloat(v) || 0));
    });
  } catch (e) {}
}
window.addEventListener("resize", readSafe);
window.addEventListener("orientationchange", function () { setTimeout(readSafe, 300); });
if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", readSafe); else readSafe();
setInterval(readSafe, 2000);

// ── 탭이 숨으면 소리 멈추기(0298) ─────────────────────────────────────────────────────────────
// 번들의 오디오 플러그인은 숨김을 게임에 "포커스 잃음"으로만 넘기고 소리는 그대로 둔다(Android 네이티브만 엔진이 멈춘다) —
// 휴대폰 브라우저·앱 안 웹뷰에서 탭을 바꿔도 음악이 계속 났다. 번들은 AudioContext 클래스를 읽어 둔 뒤라 생성자를 바꿀 수
// 없으니, 소리마다 부르는 createGain에서 컨텍스트를 모아 두고 숨으면 suspend, 보이면 resume. iOS처럼 돌아와서 resume이
// 막히면(interrupted) 다음 손길·키에서 다시 깨운다. 게임은 같은 사건으로 일시정지 창을 연다(src/app.rs `Away`).
(function () {
  var AC = window.AudioContext || window.webkitAudioContext;
  if (!AC || !AC.prototype.createGain) return;
  var seen = [];
  var orig = AC.prototype.createGain;
  AC.prototype.createGain = function () {
    if (seen.indexOf(this) < 0) seen.push(this);
    return orig.apply(this, arguments);
  };
  window.nailAudioContexts = seen; // 연기 시험(tools/test/smoke.js `bg:`)이 상태를 본다
  var each = function (f) { seen.forEach(function (c) { try { var p = f(c); if (p && p.catch) p.catch(function () {}); } catch (e) {} }); };
  var hidden = function () { return document.visibilityState === "hidden"; };
  var sync = function () { each(function (c) { return hidden() ? c.suspend() : c.resume(); }); };
  document.addEventListener("visibilitychange", sync);
  window.addEventListener("pagehide", function () { each(function (c) { return c.suspend(); }); });
  window.addEventListener("pageshow", sync);
  ["touchend", "keydown", "mousedown"].forEach(function (t) {
    window.addEventListener(t, function () {
      if (!hidden()) each(function (c) { return c.state !== "running" ? c.resume() : null; });
    }, true);
  });
})();

// 서비스 워커(sw.js): https(또는 localhost)에서만, PR 미리 보기 주소(pr-N--)에는 걸지 않는다. 새 판은 다음 실행부터(sw.js 머리 주석).
// 앱인토스 묶음(0300, toss/bridge.js가 NAIL_TOSS를 세운다)에서는 걸지 않는다 — 파일은 토스가 묶음째 준다.
if (!window.NAIL_TOSS && "serviceWorker" in navigator && (location.protocol === "https:" || location.hostname === "localhost" || location.hostname === "127.0.0.1") && !/^pr-\d+--/.test(location.hostname)) {
  window.addEventListener("load", function () { navigator.serviceWorker.register("sw.js").catch(function () {}); });
}

// ── iPhone·iPad: touchstart의 preventDefault 막기(0281) ─────────────────────────────────────
// 번들은 캔버스 touchstart마다 preventDefault를 부른다. WKWebView(홈 화면 웹앱·앱 안 브라우저)에서는 그러면 실제 키보드의
// keydown이 아예 오지 않고(WebKit 버그 206887, Safari 탭은 된다), iPadOS는 화면을 탭할 때까지 페이지에 키보드 포커스를 주지
// 않는데(버그 276640) 그 탭도 막혀 키가 영영 안 들어온다. 그래서 iOS에서만 touchstart 이벤트의 preventDefault를 아무것도
// 안 하는 것으로 덮는다(창 capture가 번들 처리기보다 먼저 돈다). 스크롤·확대는 CSS touch-action: none이, 흉내 클릭은 번들의
// touchend preventDefault가 그대로 막는다. touchmove·touchend는 건드리지 않는다.
if (ios) {
  window.addEventListener("touchstart", function (e) {
    try { Object.defineProperty(e, "preventDefault", { value: function () {}, configurable: true }); } catch (err) {}
  }, { capture: true, passive: true });
}

// ── 실제 키보드를 캔버스로(0278) ───────────────────────────────────────────────────────────
// 번들은 `canvas.onkeydown/onkeyup`만 듣고 `e.code`로 키를 가른다. 모바일 브라우저에 블루투스 키보드를 붙이면
// (1) 포커스가 캔버스 밖(문서 몸통·브라우저 UI)에 있어 키가 캔버스에 오지 않거나 — 터치 처리가 기본 동작을 막아
// 화면을 짚어도 포커스가 돌아오지 않는다 — (2) 키보드 앱(IME)을 거쳐 `code`가 비어("" · "Unidentified") 온다.
// 그래서: 캔버스를 만지면 포커스를 되돌리고, 창 전체에서 키를 받아(capture) 캔버스 밖이거나 `code`가 빈 것만
// `key`·`keyCode`(한글 두벌식 자모 포함)로 `code`를 채워 번들 처리기에 넘긴다. 정상인 것은 건드리지 않는다.
(function () {
  var canvas = document.getElementById("glcanvas");
  if (!canvas) return;
  function refocus() {
    if (document.activeElement !== canvas) { try { canvas.focus({ preventScroll: true }); } catch (e) {} }
  }
  ["touchstart", "pointerdown", "mousedown"].forEach(function (t) { canvas.addEventListener(t, refocus, { passive: true }); });
  window.addEventListener("focus", refocus);
  // 한글 입력 상태의 두벌식 자모 → 그 자리의 영문 키(쌍자음·ㅒ·ㅖ는 Shift 자리).
  var JAMO = { "ㅂ": "Q", "ㅈ": "W", "ㄷ": "E", "ㄱ": "R", "ㅅ": "T", "ㅛ": "Y", "ㅕ": "U", "ㅑ": "I", "ㅐ": "O", "ㅔ": "P",
    "ㅁ": "A", "ㄴ": "S", "ㅇ": "D", "ㄹ": "F", "ㅎ": "G", "ㅗ": "H", "ㅓ": "J", "ㅏ": "K", "ㅣ": "L",
    "ㅋ": "Z", "ㅌ": "X", "ㅊ": "C", "ㅍ": "V", "ㅠ": "B", "ㅜ": "N", "ㅡ": "M",
    "ㅃ": "Q", "ㅉ": "W", "ㄸ": "E", "ㄲ": "R", "ㅆ": "T", "ㅒ": "O", "ㅖ": "P" };
  var NAMED = { "Enter": "Enter", "Escape": "Escape", "Esc": "Escape", "Tab": "Tab", "Backspace": "Backspace", " ": "Space",
    "Spacebar": "Space", "ArrowLeft": "ArrowLeft", "ArrowRight": "ArrowRight", "ArrowUp": "ArrowUp", "ArrowDown": "ArrowDown",
    "Left": "ArrowLeft", "Right": "ArrowRight", "Up": "ArrowUp", "Down": "ArrowDown", "Shift": "ShiftLeft",
    "Control": "ControlLeft", "Alt": "AltLeft", ",": "Comma", ".": "Period", "/": "Slash", ";": "Semicolon", "'": "Quote" };
  var KEYCODE = { 8: "Backspace", 9: "Tab", 13: "Enter", 16: "ShiftLeft", 17: "ControlLeft", 18: "AltLeft", 27: "Escape",
    32: "Space", 37: "ArrowLeft", 38: "ArrowUp", 39: "ArrowRight", 40: "ArrowDown",
    186: "Semicolon", 188: "Comma", 190: "Period", 191: "Slash", 222: "Quote" };
  function good(code) { return !!code && code !== "Unidentified"; }
  function codeOf(e) {
    if (good(e.code)) return e.code;
    var k = e.key || "";
    if (/^[a-zA-Z]$/.test(k)) return "Key" + k.toUpperCase();
    if (/^[0-9]$/.test(k)) return "Digit" + k;
    if (JAMO[k]) return "Key" + JAMO[k];
    var c = e.keyCode || e.which || 0;
    var named = NAMED[k] || KEYCODE[c] || "";
    // Shift·Ctrl·Alt는 좌우가 다른 키다 — location 2 = 오른쪽(PR #12 리뷰).
    if (e.location === 2 && /Left$/.test(named)) return named.replace(/Left$/, "Right");
    if (NAMED[k]) return named;
    if (c >= 65 && c <= 90) return "Key" + String.fromCharCode(c);
    if (c >= 48 && c <= 57) return "Digit" + (c - 48);
    if (c >= 112 && c <= 123) return "F" + (c - 111);
    return named;
  }
  // 번들 처리기를 한 번 감싸, 우리가 대신 넘긴 이벤트는 번들이 빈 `code`로 또 처리하지 않게 한다.
  function bundled(type) {
    var h = canvas["on" + type];
    if (!h) return null;
    if (h.__nailOrig) return h.__nailOrig;
    var w = function (ev) { if (!ev.__nailDone) return h.call(this, ev); };
    w.__nailOrig = h;
    canvas["on" + type] = w;
    return h;
  }
  function route(type) {
    return function (e) {
      if (e.target === canvas && good(e.code)) return;
      var h = bundled(type), code = codeOf(e);
      if (!h || !code) return;
      refocus();
      e.__nailDone = true;
      h.call(canvas, {
        code: code, key: e.key, repeat: e.repeat, ctrlKey: e.ctrlKey, shiftKey: e.shiftKey, altKey: e.altKey,
        metaKey: e.metaKey, charCode: e.charCode, keyCode: e.keyCode,
        preventDefault: function () { e.preventDefault(); }
      });
    };
  }
  window.addEventListener("keydown", route("keydown"), true);
  window.addEventListener("keyup", route("keyup"), true);
})();

// WebGL이 없으면 띄우지 않는다 — 로딩 화면이 이미 안내를 띄웠다(0385). 띄우면 번들이 영어 alert만 남기고 멈춘다.
// 시작 오류 듣기는 번들을 읽은 뒤에 켠다(번들 끝의 알려진 잡음은 세지 않게).
// 토스 안(nail-toss.js가 앞서 NAIL_TOSS를 켠다)에서는 바깥으로 나가는 "다른 방법으로 하기"를 뺀다 — 다시 시도만.
if (window.NAIL_TOSS) { var nailOther = document.querySelector("#loading .note .other"); if (nailOther) nailOther.remove(); }
if (!window.__nailNoGl) {
  if (window.__nailLoading && window.__nailLoading.watch) window.__nailLoading.watch();
  load("nail.wasm");
}
})();
