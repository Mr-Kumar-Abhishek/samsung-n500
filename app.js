const LCD_W = 128;
const LCD_H = 64;
const PAD = 2;
const SCALE = 2;

const canvas = document.getElementById("lcd");
const ctx = canvas.getContext("2d");
const handsetEl = document.getElementById("handset");
const ledEl = document.getElementById("status-led");
const statusEl = document.getElementById("status");

let wasm = null;

function applyCasing(code) {
  const names = ["silver", "black", "darkgray", "skyblue"];
  const c = names[code] || "silver";
  handsetEl.className = `handset casing-${c}`;
  document.querySelectorAll(".swatch").forEach((b) => {
    b.classList.toggle("active", b.dataset.casing === c);
  });
}

function applyLed(code) {
  const names = ["off", "green", "blue", "red", "amber", "violet"];
  ledEl.className = `led led-${names[code] || "blue"}`;
}

function blitFramebuffer(bytes, backlightOn) {
  ctx.fillStyle = backlightOn ? "#4fa3ff" : "#2c5a8a";
  ctx.fillRect(0, 0, (LCD_W + PAD * 2) * SCALE, (LCD_H + PAD * 2) * SCALE);
  ctx.fillStyle = "#08182e";

  for (let y = 0; y < LCD_H; y++) {
    for (let x = 0; x < LCD_W; x++) {
      const bitIndex = y * LCD_W + x;
      const byteIdx = bitIndex >> 3;
      const bitMask = 1 << (7 - (bitIndex & 7));
      if ((bytes[byteIdx] & bitMask) !== 0) {
        ctx.fillRect((x + PAD) * SCALE, (y + PAD) * SCALE, SCALE, SCALE);
      }
    }
  }
}

function refreshWasm() {
  if (!wasm) return;
  const ptr = wasm.n500_fb_ptr();
  const len = wasm.n500_fb_len();
  const mem = new Uint8Array(wasm.memory.buffer, ptr, len);
  blitFramebuffer(mem, wasm.n500_backlight() !== 0);
  applyLed(wasm.n500_led());
  applyCasing(wasm.n500_color());
}

function pressKey(code, longPress = 0) {
  if (!wasm) return;
  wasm.n500_key(code, longPress);
  refreshWasm();
}

document.querySelectorAll(".key").forEach((btn) => {
  btn.addEventListener("click", () => pressKey(Number(btn.dataset.key), 0));
});

document.querySelectorAll(".swatch").forEach((btn, idx) => {
  btn.addEventListener("click", () => applyCasing(idx));
});

window.addEventListener("keydown", (e) => {
  const k = e.key.toLowerCase();
  const map = {
    "0": 0, "1": 1, "2": 2, "3": 3, "4": 4,
    "5": 5, "6": 6, "7": 7, "8": 8, "9": 9,
    "*": 10, "#": 11, q: 12, e: 13, w: 14, s: 15, c: 16, x: 17, i: 18, b: 19,
  };
  if (k === "l") {
    pressKey(11, 1);
  } else if (k in map) {
    pressKey(map[k], 0);
  }
});

async function boot() {
  try {
    const resp = await fetch("pkg/n500_wasm.wasm");
    if (!resp.ok) throw new Error(`HTTP ${resp.status}`);
    let instance;
    if (WebAssembly.instantiateStreaming) {
      try {
        ({ instance } = await WebAssembly.instantiateStreaming(resp.clone(), {}));
      } catch {
        const buf = await resp.arrayBuffer();
        ({ instance } = await WebAssembly.instantiate(buf, {}));
      }
    } else {
      const buf = await resp.arrayBuffer();
      ({ instance } = await WebAssembly.instantiate(buf, {}));
    }
    wasm = instance.exports;
    wasm.n500_init();
    refreshWasm();
    statusEl.textContent = "WASM OS Running (128×64 #![no_std])";
    setInterval(() => {
      wasm.n500_tick();
      refreshWasm();
    }, 1000);
  } catch (err) {
    statusEl.textContent = `Offline / Preview Mode (${err.message})`;
  }
}

boot();
