// 연기 시험과 CI의 시작 검사가 같은 헤드리스 Chromium·SwiftShader 설정을 쓴다.
const { chromium } = require('playwright');

function launchBrowser() {
  return chromium.launch({
    args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'],
  });
}

async function preflight() {
  let browser;
  try {
    browser = await launchBrowser();
  } catch (error) {
    // 2만 OS 의존성 설치를 시도할 수 있다. 다른 오류(모듈·WebGL·종료)는 그대로 실패한다.
    console.error(error);
    process.exitCode = 2;
    return;
  }
  try {
    const page = await browser.newPage();
    const drawn = await page.evaluate(() => {
      const canvas = document.createElement('canvas');
      canvas.width = canvas.height = 1;
      const gl = canvas.getContext('webgl') || canvas.getContext('webgl2');
      if (!gl) return false;
      gl.clearColor(1, 0, 0, 1);
      gl.clear(gl.COLOR_BUFFER_BIT);
      const pixel = new Uint8Array(4);
      gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, pixel);
      return pixel[0] === 255 && pixel[1] === 0 && pixel[2] === 0 && pixel[3] === 255;
    });
    if (!drawn) throw new Error('Chromium WebGL could not draw the preflight pixel');
    console.log('Chromium WebGL preflight passed');
  } finally {
    await browser.close();
  }
}

module.exports = { launchBrowser };

if (require.main === module) {
  preflight().catch(error => {
    console.error(error);
    process.exitCode = 1;
  });
}
