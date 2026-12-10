package io.github.aimenjoe.dev.nailweb;

// 웹뷰 개발판 셸(docs/decisions/0376). 개발판 웹을 전체 화면 WebView 하나로 띄운다 — 게임은 웹판 그대로(wasm),
// 이 파일은 웹이 못 하는 셋만 맡는다:
//   1) 패드: Android WebView는 Gamepad API에 패드를 넘기지 않는다(getGamepads()가 빈 칸 — 0376 "왜").
//      그래서 패드의 키·축 사건을 여기서 받아(WebView에 가기 전에 삼킨다 — 안 그러면 D패드가 화살표로, B가 뒤로로
//      한 번 더 들어간다) 표준 배치(W3C "standard" mapping) 상태로 모아 두고, `NailPad.state()`로 읽게 한다.
//      web/nail-host.js가 window.NailPad를 보면 navigator.getGamepads를 이것으로 바꿔 끼운다.
//   2) 뒤로: 화면·기기의 뒤로는 게임의 뒤로(Esc)를 한 번 보낸다(toss/bridge.js와 같다, 0300). 앱 닫기는 홈.
//   3) 화면: 가로 고정·몰입 전체 화면·화면 켜 둠. 앱이 내려가면 WebView를 멈춘다(탭 숨김 → 게임 일시정지, 0298).
// 패드 번호는 네이티브 판(third_party/miniquad MainActivity·keycodes.rs)과 같은 키·축을 본다: 오른쪽 스틱 AXIS_Z/RZ, D패드 HAT_X/Y.

import android.app.Activity;
import android.content.Context;
import android.content.Intent;
import android.hardware.input.InputManager;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.os.VibrationEffect;
import android.os.Vibrator;
import android.view.InputDevice;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.View;
import android.view.Window;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import android.graphics.Bitmap;
import android.util.Log;
import android.webkit.ConsoleMessage;
import android.webkit.JavascriptInterface;
import android.webkit.WebResourceError;
import android.webkit.WebResourceResponse;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceRequest;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.window.OnBackInvokedCallback;
import android.window.OnBackInvokedDispatcher;

public class MainActivity extends Activity implements InputManager.InputDeviceListener {
    static final String TAG = "NailWeb";
    static final int MAX_RETRIES = 10;
    static final long RETRY_MS = 3000;
    int retries;
    // 개발판 웹(release/** 를 마지막에 push한 갈래, CLAUDE.md "갈래"). 빌드 때 바꿀 수 있다(tools/android/webview_apk.sh NAIL_WEB_URL).
    static final String URL = "https://dev--nail-under-the-roots.netlify.app/";

    // 표준 배치 버튼 번호(W3C Gamepad "standard"): 0 A · 1 B · 2 X · 3 Y · 4 LB · 5 RB · 6 LT · 7 RT · 8 선택 · 9 시작
    // · 10 왼스틱 · 11 오른스틱 · 12~15 D패드 위·아래·왼·오 · 16 홈.
    static int buttonOf(int keyCode) {
        switch (keyCode) {
            case KeyEvent.KEYCODE_BUTTON_A: return 0;
            case KeyEvent.KEYCODE_DPAD_CENTER: return 0;
            case KeyEvent.KEYCODE_BUTTON_B: return 1;
            case KeyEvent.KEYCODE_BUTTON_X: return 2;
            case KeyEvent.KEYCODE_BUTTON_Y: return 3;
            case KeyEvent.KEYCODE_BUTTON_L1: return 4;
            case KeyEvent.KEYCODE_BUTTON_R1: return 5;
            case KeyEvent.KEYCODE_BUTTON_L2: return 6;
            case KeyEvent.KEYCODE_BUTTON_R2: return 7;
            case KeyEvent.KEYCODE_BUTTON_SELECT: return 8;
            case KeyEvent.KEYCODE_BACK: return 8; // 패드에서 온 뒤로(옛 Xbox 배치의 "보기")
            case KeyEvent.KEYCODE_BUTTON_START: return 9;
            case KeyEvent.KEYCODE_MENU: return 9;
            case KeyEvent.KEYCODE_BUTTON_THUMBL: return 10;
            case KeyEvent.KEYCODE_BUTTON_THUMBR: return 11;
            case KeyEvent.KEYCODE_DPAD_UP: return 12;
            case KeyEvent.KEYCODE_DPAD_DOWN: return 13;
            case KeyEvent.KEYCODE_DPAD_LEFT: return 14;
            case KeyEvent.KEYCODE_DPAD_RIGHT: return 15;
            case KeyEvent.KEYCODE_BUTTON_MODE: return 16;
            default: return -1;
        }
    }

    static boolean fromPad(int source) {
        return (source & InputDevice.SOURCE_GAMEPAD) == InputDevice.SOURCE_GAMEPAD
            || (source & InputDevice.SOURCE_JOYSTICK) == InputDevice.SOURCE_JOYSTICK;
    }

    static boolean isPadDevice(InputDevice d) {
        return d != null && !d.isVirtual() && fromPad(d.getSources());
    }

    /** 패드 상태. 쓰기는 UI 스레드(입력 사건), 읽기는 JS 다리 스레드라 한 덩어리로 잠근다. */
    final class Pad {
        int keys;    // 키 사건으로 눌린 버튼 비트
        int tapped;  // 지난 읽기 뒤에 눌린 적이 있는 비트 — 웹은 프레임마다 읽으니, 그 사이에 눌렀다 뗀 짧은 누름도 한 번은 보이게
        int hat;     // HAT 축으로 눌린 D패드 비트(12~15)
        float lx, ly, rx, ry, lt, rt;
        boolean present;
        int lastDevice = -1;

        synchronized String state() {
            if (!present) return "";
            int mask = keys | tapped | hat | (lt > 0.5f ? 1 << 6 : 0) | (rt > 0.5f ? 1 << 7 : 0);
            tapped = 0;
            return mask + " " + lx + " " + ly + " " + rx + " " + ry + " " + lt + " " + rt;
        }
    }

    final Pad pad = new Pad();
    WebView web;
    InputManager inputs;
    final Handler ui = new Handler(Looper.getMainLooper());

    /** JS 쪽 이름 `NailPad`(web/nail-host.js). 다리 스레드에서 불린다. */
    final class Bridge {
        @JavascriptInterface
        public String state() {
            return pad.state();
        }

        /** 진동(패드의 vibrationActuator 대신): 길이 ms, 세기 0..1. 패드에 진동기가 없으면 아무것도 안 한다. */
        @JavascriptInterface
        public void rumble(final int ms, final float strong, final float weak) {
            ui.post(new Runnable() {
                @Override
                public void run() {
                    vibrate(ms, Math.max(strong, weak));
                }
            });
        }
    }

    @SuppressWarnings("deprecation")
    void vibrate(int ms, float power) {
        int id;
        synchronized (pad) { id = pad.lastDevice; }
        InputDevice d = InputDevice.getDevice(id);
        if (d == null || ms <= 0) return;
        Vibrator v = d.getVibrator();
        if (v == null || !v.hasVibrator()) return;
        int amp = Math.max(1, Math.min(255, Math.round(power * 255f)));
        try {
            v.vibrate(VibrationEffect.createOneShot(Math.min(ms, 2000), amp));
        } catch (RuntimeException e) {
            // 진동은 덤이다 — 권한·기기 사정으로 안 되면 넘어간다.
        }
    }

    @Override
    protected void onCreate(Bundle saved) {
        super.onCreate(saved);
        Window w = getWindow();
        w.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);

        WebView.setWebContentsDebuggingEnabled(true); // 개발판: chrome://inspect 로 콘솔을 본다
        web = new WebView(this);
        web.setBackgroundColor(0xff000000);
        // 패드의 방향 키가 오면 Android가 포커스 쥔 뷰에 기본 강조를 덧칠한다(API 26+) — 게임 화면 전체가 뷰 하나라 끈다.
        web.setDefaultFocusHighlightEnabled(false);
        WebSettings s = web.getSettings();
        s.setJavaScriptEnabled(true);
        s.setDomStorageEnabled(true);        // 기록·설정(localStorage, src/profile.rs·prefs.rs)
        s.setMediaPlaybackRequiresUserGesture(false);
        s.setMixedContentMode(WebSettings.MIXED_CONTENT_NEVER_ALLOW);
        s.setSupportZoom(false);
        s.setBuiltInZoomControls(false);
        s.setUserAgentString(s.getUserAgentString() + " NailWebShell/1");
        web.addJavascriptInterface(new Bridge(), "NailPad");
        // 웹의 콘솔·페이지 오류를 logcat(태그 NailWeb)에 — 연기 시험(android-smoke.sh)과 기기 판정 때 본다.
        web.setWebChromeClient(new WebChromeClient() {
            @Override
            public boolean onConsoleMessage(ConsoleMessage m) {
                Log.i(TAG, "console " + m.messageLevel() + " " + m.sourceId() + ":" + m.lineNumber() + " " + m.message());
                return true;
            }
        });
        web.setWebViewClient(new WebViewClient() {
            @Override
            public void onPageStarted(WebView view, String url, Bitmap icon) {
                Log.i(TAG, "page start " + url);
            }

            @Override
            public void onPageFinished(WebView view, String url) {
                Log.i(TAG, "page done " + url);
            }

            @Override
            public void onReceivedError(WebView view, WebResourceRequest req, WebResourceError err) {
                Log.w(TAG, "error " + err.getErrorCode() + " " + err.getDescription() + " " + req.getUrl());
                // 첫 화면을 못 받았으면(켤 때 망이 잠깐 없음 — 서비스 워커 캐시도 아직 없을 때) 조금 뒤 다시 받는다.
                if (req.isForMainFrame() && retries < MAX_RETRIES) {
                    retries++;
                    ui.postDelayed(new Runnable() {
                        @Override
                        public void run() {
                            web.loadUrl(URL);
                        }
                    }, RETRY_MS);
                }
            }

            @Override
            public void onReceivedHttpError(WebView view, WebResourceRequest req, WebResourceResponse res) {
                Log.w(TAG, "http " + res.getStatusCode() + " " + req.getUrl());
            }

            // 게임 주소 밖(크레딧·공식 페이지 링크)은 기기의 브라우저로 연다.
            @Override
            public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest req) {
                Uri u = req.getUrl();
                if (u.getHost() != null && u.getHost().equals(Uri.parse(URL).getHost())) return false;
                try {
                    startActivity(new Intent(Intent.ACTION_VIEW, u));
                } catch (RuntimeException e) {
                    // 열 앱이 없으면(브라우저가 막힌 기기) 그냥 둔다.
                }
                return true;
            }
        });
        // 패드 사건은 Activity가 먼저 받는다(dispatchKeyEvent·dispatchGenericMotionEvent) — WebView 포커스와 무관.
        web.setFocusable(true);
        web.setFocusableInTouchMode(true);
        setContentView(web);
        web.requestFocus();

        inputs = (InputManager) getSystemService(Context.INPUT_SERVICE);
        inputs.registerInputDeviceListener(this, ui);
        recountPads();

        // Android 13+: 뒤로는 콜백으로 온다(매니페스트 enableOnBackInvokedCallback — 16부터는 targetSdk 36이면 이 길뿐).
        if (Build.VERSION.SDK_INT >= 33) {
            getOnBackInvokedDispatcher().registerOnBackInvokedCallback(
                OnBackInvokedDispatcher.PRIORITY_DEFAULT,
                new OnBackInvokedCallback() {
                    @Override
                    public void onBackInvoked() {
                        sendEsc();
                    }
                });
        }

        if (saved != null) web.restoreState(saved);
        if (web.getUrl() == null) web.loadUrl(URL);
    }

    @Override
    protected void onSaveInstanceState(Bundle out) {
        super.onSaveInstanceState(out);
        web.saveState(out);
    }

    // ── 화면 ──────────────────────────────────────────────────────────────────────────────
    @SuppressWarnings("deprecation")
    void immersive() {
        Window w = getWindow();
        if (Build.VERSION.SDK_INT >= 30) {
            w.setDecorFitsSystemWindows(false);
            WindowInsetsController c = w.getInsetsController();
            if (c != null) {
                c.hide(WindowInsets.Type.systemBars());
                c.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
            }
        } else {
            w.getDecorView().setSystemUiVisibility(
                View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                    | View.SYSTEM_UI_FLAG_FULLSCREEN
                    | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                    | View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                    | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                    | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN);
        }
    }

    @Override
    public void onWindowFocusChanged(boolean focus) {
        super.onWindowFocusChanged(focus);
        if (focus) immersive();
    }

    @Override
    protected void onResume() {
        super.onResume();
        web.onResume();
        web.resumeTimers();
        immersive();
    }

    @Override
    protected void onPause() {
        // 탭 숨김과 같다: 웹 쪽이 visibilitychange로 일시정지 창을 열고 소리를 멈춘다(0298).
        web.onPause();
        web.pauseTimers();
        synchronized (pad) {
            pad.keys = 0;
            pad.tapped = 0;
            pad.hat = 0;
        }
        super.onPause();
    }

    @Override
    protected void onDestroy() {
        if (inputs != null) inputs.unregisterInputDeviceListener(this);
        web.destroy();
        super.onDestroy();
    }

    // ── 뒤로 = 게임의 Esc ─────────────────────────────────────────────────────────────────
    static final String ESC_DOWN =
        "window.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',code:'Escape',keyCode:27,bubbles:true}))";
    static final String ESC_UP =
        "window.dispatchEvent(new KeyboardEvent('keyup',{key:'Escape',code:'Escape',keyCode:27,bubbles:true}))";

    long lastEsc;

    void sendEsc() {
        // 같은 뒤로가 콜백과 키 사건 두 길로 올 수 있다 — 한 번만.
        long now = android.os.SystemClock.uptimeMillis();
        if (now - lastEsc < 200) return;
        lastEsc = now;
        web.evaluateJavascript(ESC_DOWN, null);
        ui.postDelayed(new Runnable() {
            @Override
            public void run() {
                web.evaluateJavascript(ESC_UP, null);
            }
        }, 60);
    }

    @SuppressWarnings("deprecation")
    @Override
    public void onBackPressed() {
        sendEsc(); // 앱을 닫지 않는다 — 닫기는 홈·최근 앱에서
    }

    // ── 패드 ──────────────────────────────────────────────────────────────────────────────
    @Override
    public boolean dispatchKeyEvent(KeyEvent e) {
        int code = e.getKeyCode();
        if (fromPad(e.getSource()) || KeyEvent.isGamepadButton(code)) {
            int b = buttonOf(code);
            if (b >= 0) {
                synchronized (pad) {
                    pad.present = true;
                    pad.lastDevice = e.getDeviceId();
                    if (e.getAction() == KeyEvent.ACTION_DOWN) {
                        pad.keys |= 1 << b;
                        pad.tapped |= 1 << b;
                    }
                    else if (e.getAction() == KeyEvent.ACTION_UP) pad.keys &= ~(1 << b);
                }
            }
            return true; // 삼킨다: WebView가 D패드를 화살표로, 시스템이 B를 뒤로로 다시 넣지 않게
        }
        if (code == KeyEvent.KEYCODE_BACK) {
            if (e.getAction() == KeyEvent.ACTION_UP && !e.isCanceled()) sendEsc();
            return true;
        }
        return super.dispatchKeyEvent(e);
    }

    static float axis(MotionEvent e, InputDevice d, int axis) {
        float v = e.getAxisValue(axis);
        InputDevice.MotionRange r = d == null ? null : d.getMotionRange(axis, e.getSource());
        float flat = r == null ? 0f : r.getFlat();
        return Math.abs(v) > flat ? v : 0f;
    }

    @Override
    public boolean dispatchGenericMotionEvent(MotionEvent e) {
        if ((e.getSource() & InputDevice.SOURCE_JOYSTICK) == InputDevice.SOURCE_JOYSTICK
                && e.getAction() == MotionEvent.ACTION_MOVE) {
            InputDevice d = e.getDevice();
            float hx = e.getAxisValue(MotionEvent.AXIS_HAT_X);
            float hy = e.getAxisValue(MotionEvent.AXIS_HAT_Y);
            float lt = Math.max(e.getAxisValue(MotionEvent.AXIS_LTRIGGER), e.getAxisValue(MotionEvent.AXIS_BRAKE));
            float rt = Math.max(e.getAxisValue(MotionEvent.AXIS_RTRIGGER), e.getAxisValue(MotionEvent.AXIS_GAS));
            synchronized (pad) {
                pad.present = true;
                pad.lastDevice = e.getDeviceId();
                pad.lx = axis(e, d, MotionEvent.AXIS_X);
                pad.ly = axis(e, d, MotionEvent.AXIS_Y);
                pad.rx = axis(e, d, MotionEvent.AXIS_Z);
                pad.ry = axis(e, d, MotionEvent.AXIS_RZ);
                pad.lt = lt;
                pad.rt = rt;
                pad.hat = (hy < -0.5f ? 1 << 12 : 0) | (hy > 0.5f ? 1 << 13 : 0)
                    | (hx < -0.5f ? 1 << 14 : 0) | (hx > 0.5f ? 1 << 15 : 0);
            }
            return true; // 삼킨다: 안 그러면 Android가 스틱·HAT를 D패드 키로 바꿔 다시 넣는다
        }
        return super.dispatchGenericMotionEvent(e);
    }

    void recountPads() {
        boolean any = false;
        for (int id : InputDevice.getDeviceIds()) {
            if (isPadDevice(InputDevice.getDevice(id))) any = true;
        }
        synchronized (pad) {
            pad.present = any;
            if (!any) {
                pad.keys = 0;
                pad.hat = 0;
                pad.lx = pad.ly = pad.rx = pad.ry = pad.lt = pad.rt = 0f;
            }
        }
    }

    @Override
    public void onInputDeviceAdded(int id) {
        recountPads();
    }

    @Override
    public void onInputDeviceRemoved(int id) {
        recountPads();
    }

    @Override
    public void onInputDeviceChanged(int id) {
        recountPads();
    }
}
