// The page is a thin shell. The game itself is the same program as the Windows app, compiled to WebAssembly.
// Nothing is sent anywhere: the progress stays in this browser (localStorage) and all files come from this site.
import init, { Game } from "./pkg/almighty24_web.js";

const KEY = "almighty24.progress";
const canvas = document.getElementById("screen");
const ctx2d = canvas.getContext("2d", { alpha: false });
const STEP = 1000 / 30; // at most 30 frames per second while something moves

let game, memory, dpr = 1, w = 0, h = 0;
// How sharp the picture is, from 0.5 to the device pixel ratio. The page lowers it when frames are slow, so the movement stays smooth.
let quality = 1, maxQuality = 1, cost = 8, lastChange = 0;
let last = 0, running = false, dirty = true, active = true;
let image = null;

// ---- sound: the same WAV files as the other apps, played one at a time (a new sound replaces the old one) ----
let audio = null, source = null;
function ensureAudio() {
  if (!audio) { const A = window.AudioContext || window.webkitAudioContext; if (A) audio = new A(); }
  if (audio && audio.state === "suspended" && active) audio.resume();
}
function stopSound() { try { source && source.stop(); } catch (_) {} source = null; }
function canSound() { return active && !document.hidden && document.hasFocus(); }
async function playWav(bytes) {
  if (!audio || !canSound() || !bytes.length) return;
  try {
    const buf = await audio.decodeAudioData(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength));
    if (!canSound()) return;
    stopSound();
    const s = audio.createBufferSource();
    s.buffer = buf; s.connect(audio.destination); s.start();
    source = s;
  } catch (_) {}
}

// ---- drawing ----
function resize() {
  maxQuality = Math.min(window.devicePixelRatio || 1, 2);
  quality = Math.min(Math.max(quality, 0.5), maxQuality);
  dpr = quality;
  w = Math.max(1, Math.round(window.innerWidth * dpr)); h = Math.max(1, Math.round(window.innerHeight * dpr));
  canvas.width = w; canvas.height = h; image = null; dirty = true;
}

function adapt(t, ms) {
  cost = cost * 0.8 + ms * 0.2;
  if (t - lastChange < 1500) return;
  if (cost > 22 && quality > 0.5) { quality = Math.max(0.5, quality * 0.8); lastChange = t; resize(); }
  else if (cost < 9 && quality < maxQuality) { quality = Math.min(maxQuality, quality * 1.15); lastChange = t; resize(); }
}

function draw(now) {
  const t0 = performance.now();
  const ptr = game.frame(w, h, now / 1000);
  if (!image || image.width !== w || image.height !== h) image = new ImageData(w, h);
  image.data.set(new Uint8ClampedArray(memory.buffer, ptr, w * h * 4));
  ctx2d.putImageData(image, 0, 0);
  adapt(now, performance.now() - t0);
  const k = game.sound_kind();
  if (k >= 0) {
    playWav(game.sound_wav());
    // The phone buzzes together with the sound (where the browser allows it).
    const b = game.sound_buzz();
    if (b.length && navigator.vibrate) navigator.vibrate(Array.from(b));
  }
  if (game.muted()) stopSound();
  const save = game.take_save();
  if (save !== undefined && save !== null) { try { localStorage.setItem(KEY, save); } catch (_) {} }
  const url = game.take_url();
  if (url && url.startsWith("https://github.com/pmsnascimento/")) window.open(url, "_blank", "noopener,noreferrer");
}

function loop(t) {
  running = false;
  if (!active || document.hidden) return;
  if (dirty || game.animating()) {
    if (t - last >= STEP || dirty) { last = t; dirty = false; draw(t); }
    schedule();
  }
}
function schedule() { if (!running) { running = true; requestAnimationFrame(loop); } }
function wake() { dirty = true; schedule(); }

// ---- input ----
let down = null; // {x, y, id, moved, ty}
const pos = (e) => { const r = canvas.getBoundingClientRect(); return [(e.clientX - r.left) * w / r.width, (e.clientY - r.top) * h / r.height]; };
canvas.addEventListener("pointerdown", (e) => {
  ensureAudio();
  canvas.setPointerCapture(e.pointerId);
  const [x, y] = pos(e);
  down = { x, y, id: e.pointerId, moved: false, ty: e.clientY };
  game.press(x, y); wake();
});
canvas.addEventListener("pointermove", (e) => {
  const [x, y] = pos(e);
  if (down && e.pointerId === down.id) {
    if (!down.moved && Math.abs(e.clientY - down.ty) > 10) down.moved = true;
    if (down.moved) { game.wheel((e.clientY - down.ty) * dpr); down.ty = e.clientY; wake(); return; }
  }
  if (game.hover(x, y)) wake();
});
const up = (e) => {
  if (!down || e.pointerId !== down.id) return;
  const [x, y] = pos(e);
  // A drag only scrolls: the press is cancelled by releasing far away from every button.
  if (down.moved || e.type === "pointercancel") game.release(-10000, -10000); else game.release(x, y);
  down = null; wake();
};
canvas.addEventListener("pointerup", up);
canvas.addEventListener("pointercancel", up);
canvas.addEventListener("wheel", (e) => { e.preventDefault(); game.wheel(-e.deltaY * (e.deltaMode === 1 ? 16 : 1) * dpr); wake(); }, { passive: false });
canvas.addEventListener("contextmenu", (e) => e.preventDefault());
window.addEventListener("keydown", (e) => { if (e.key === "Escape" || e.key === "BrowserBack") { game.key_back(); wake(); } });

// ---- silence when the page is hidden or not in focus ----
function setActive(on) {
  active = on && !document.hidden;
  if (!active) { stopSound(); if (audio && audio.state === "running") audio.suspend(); }
  else { if (audio && audio.state === "suspended") audio.resume(); wake(); }
}
window.addEventListener("blur", () => setActive(false));
window.addEventListener("focus", () => setActive(true));
document.addEventListener("visibilitychange", () => setActive(!document.hidden));
window.addEventListener("resize", () => { resize(); wake(); });
window.addEventListener("pagehide", () => { const s = game && game.take_save(); if (s) { try { localStorage.setItem(KEY, s); } catch (_) {} } });

// ---- start ----
(async () => {
  const wasm = await init();
  memory = wasm.memory;
  let stored = null;
  try { stored = localStorage.getItem(KEY); } catch (_) {}
  const dark = window.matchMedia && window.matchMedia("(prefers-color-scheme: dark)").matches;
  const lang = (navigator.language || "en").split("-")[0].toLowerCase();
  game = new Game(stored, dark, lang, Date.now());
  active = !document.hidden && document.hasFocus();
  resize(); wake();
  if ("serviceWorker" in navigator) navigator.serviceWorker.register("sw.js").catch(() => {});
})();
