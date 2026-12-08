/*
  RetroSaver host.

  This file knows nothing about any particular screensaver. Its whole job is:

    1. pick a screensaver module (from ?saver=..., default "skyline"),
    2. give it the canvas and its options,
    3. call its frame() function once per display refresh,
    4. handle the things every screensaver shares: fullscreen, restarting,
       hiding the mouse pointer, window resizes, and the fade between scenes.

  THE MODULE CONTRACT
  -------------------
  A screensaver is an ES module in js/savers/ that exports:

      export const settings = [ { key, label, type, default, ... }, ... ]
      export function create(canvas, options) -> { frame(dt), done? }

    settings the user-adjustable options. The setup page builds its controls
             from this table; see skyline.js for the field meanings.
    canvas   the <canvas> element. The module sets canvas.width / height to
             whatever internal resolution it wants; CSS stretches it to fill
             the window.
    options  a plain object: saved settings overlaid with the URL query.
             Values may be strings (URL) or numbers (saved), so modules
             parse and range-check what they read.
    frame    called every animation frame with dt = seconds since the last
             frame.
    done     optional. If frame() ever sets done = true on the returned
             object, the host fades out and builds a fresh scene.

  A module never registers its own event listeners or timers, which is what
  lets the host throw a scene away and build a new one without leaks.
*/

import { SAVERS, resolveSaver } from './savers/index.js';
import { loadSettings } from './store.js';

const FADE_MS = 1500;        // keep in sync with --fade-ms in css/styles.css
const IDLE_MS = 2500;        // mouse stillness before pointer + hint hide
const MAX_DT = 0.1;          // seconds; see the loop below for why

const canvas = document.getElementById('stage');
const query = Object.fromEntries(new URLSearchParams(location.search));
const saverName = resolveSaver(query.saver);

/*
  Options, lowest priority first: the module's own defaults (applied inside
  the module), then whatever the setup page saved, then the URL. Letting the
  URL win means a link like ?speed=5 is a one-off override that does not
  disturb the saved settings.
*/
const options = { ...loadSettings(saverName), ...query };

// The setup page embeds this page in a frame with ?preview=1. In that mode
// the key hints would be clutter, and the keys themselves do not apply.
const isPreview = Boolean(query.preview);
if (isPreview) document.body.classList.add('preview');

let saverModule = null;      // the imported module
let scene = null;            // the live { frame, done } object
let restarting = false;      // true while a fade-out/fade-in is in flight

/* Build a brand new scene on the canvas, replacing whatever was there. */
function build() {
  scene = saverModule.create(canvas, options);
}

/* Fade to black, build a new scene, fade back in. */
function restart() {
  if (restarting) return;
  restarting = true;
  canvas.classList.add('faded');
  setTimeout(() => {
    build();
    canvas.classList.remove('faded');
    restarting = false;
  }, FADE_MS);
}

/* ---- main loop ---------------------------------------------------------- */

let last = performance.now();

function loop(now) {
  /*
    dt is clamped because browsers stop calling requestAnimationFrame for
    hidden tabs. Without the clamp, coming back after ten minutes would hand
    the screensaver dt = 600 and it would try to simulate ten minutes of
    animation in one frame.
  */
  const dt = Math.min((now - last) / 1000, MAX_DT);
  last = now;

  if (scene && !restarting) {
    scene.frame(dt);
    if (scene.done) restart();
  }
  requestAnimationFrame(loop);
}

/* ---- shared controls ---------------------------------------------------- */

function toggleFullscreen() {
  if (document.fullscreenElement) document.exitFullscreen();
  else document.documentElement.requestFullscreen();
}

if (!isPreview) {
  window.addEventListener('keydown', (e) => {
    const key = e.key.toLowerCase();
    if (key === 'f') toggleFullscreen();
    if (key === 'r') restart();
    if (key === 's') location.href = `setup.html?saver=${saverName}`;
  });
  window.addEventListener('dblclick', toggleFullscreen);
}

// Hide the pointer and the key hints once the mouse has been still a while.
let idleTimer = null;
function wake() {
  document.body.classList.remove('idle');
  clearTimeout(idleTimer);
  idleTimer = setTimeout(() => document.body.classList.add('idle'), IDLE_MS);
}
window.addEventListener('mousemove', wake);
wake();

/*
  A resize changes how many low-res pixels fit on screen, so the scene has to
  be rebuilt. Dragging a window edge fires dozens of resize events, so wait
  until they stop for a moment (a "debounce") before rebuilding.
*/
let resizeTimer = null;
window.addEventListener('resize', () => {
  clearTimeout(resizeTimer);
  resizeTimer = setTimeout(build, 250);
});

/* ---- go ----------------------------------------------------------------- */

saverModule = await SAVERS[saverName].load();
build();
requestAnimationFrame(loop);
