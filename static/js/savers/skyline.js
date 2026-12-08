/*
  Skyline - a city at night that assembles itself one light at a time.

  THE TRICK
  ---------
  Nothing ever draws a building. The buildings are pure black on a black sky,
  so they are invisible. What you see is only:

    - window lights, which can only appear INSIDE a building's outline, and
    - stars, which can only appear OUTSIDE one.

  Every frame the screensaver throws a handful of darts at random pixels.
  A dart that lands on a window position switches that window on (or
  occasionally off). A dart that lands in the sky occasionally leaves a star.
  Over a few minutes the skyline emerges out of the dark purely from where
  lights are and are not allowed to be.

  RESOLUTION
  ----------
  The canvas is drawn at a fraction of the screen's resolution: one canvas
  pixel ("cell") covers `px` x `px` screen pixels, and CSS scales it up with
  hard edges. All coordinates in this file are in cells.

  OPTIONS
  -------
  Every option is declared once, in the `settings` table below. That table
  is the single source of truth: this module reads its defaults and limits
  from it, and the setup page (setup.html) builds its sliders from it.
*/

/* ---- settings ----------------------------------------------------------- */

/*
  The user-adjustable options. Building height, building count, the pace of
  lights and stars, and the rooftop flasher are the controls that other
  recreations of the original module agree on; the rest are conveniences for
  a browser.

    key      name in the URL query and in saved settings
    type     "range" (a slider) or "toggle" (a checkbox, stored as 1 / 0)
    default  value used when nothing is saved and nothing is in the URL
*/
export const settings = [
  { key: 'speed', label: 'Speed', type: 'range',
    min: 0.1, max: 5, step: 0.1, default: 1, unit: 'x',
    hint: 'How quickly window lights and stars appear.' },
  { key: 'height', label: 'Building height', type: 'range',
    min: 15, max: 90, step: 1, default: 62, unit: '%',
    hint: 'Tallest possible building, as a share of the screen.' },
  { key: 'buildings', label: 'Buildings', type: 'range',
    min: 10, max: 200, step: 5, default: 100, unit: '%',
    hint: 'How crowded the skyline is.' },
  { key: 'stars', label: 'Stars', type: 'range',
    min: 0, max: 5, step: 0.1, default: 1, unit: 'x',
    hint: 'How full the sky eventually gets.' },
  { key: 'meteors', label: 'Shooting stars', type: 'range',
    min: 0, max: 30, step: 1, default: 4, unit: '/min' },
  { key: 'flasher', label: 'Rooftop flasher', type: 'toggle', default: 1,
    hint: 'Blinking red light on the tallest building.' },
  { key: 'px', label: 'Pixel size', type: 'range',
    min: 1, max: 8, step: 1, default: 3, unit: 'px',
    hint: 'Screen pixels per drawn pixel. Bigger is chunkier.' },
  { key: 'minutes', label: 'New city every', type: 'range',
    min: 1, max: 60, step: 1, default: 15, unit: 'min' },
];

/* ---- tunables (not exposed to the user) --------------------------------- */

const BLACK = '#000';

// Mostly warm incandescent yellows, with the odd cool fluorescent office.
// Repeating an entry is the cheap way to make it more likely to be picked.
const WINDOW_COLOURS = [
  '#ffd84a', '#ffd84a', '#ffd84a',
  '#f5c21b', '#f5c21b',
  '#ffe98a', '#ffe98a',
  '#fff3c4',
  '#a9d4ff',
];

// Star brightness levels, dimmest to brightest. Index 0 means "no star".
const STAR_SHADES = [BLACK, '#4a4f5c', '#7d8494', '#b9bfcc', '#ffffff'];

/*
  How many darts are thrown per second, per cell of canvas, at speed 1.
  At this rate a skyline takes roughly four minutes to fill in - slow enough
  that you notice it HAS changed rather than watch it changing.
*/
const DARTS_PER_CELL_PER_SEC = 0.005;

const CELLS_PER_BUILDING = 14;        // canvas width per building at 100%
const WINDOW_OFF_CHANCE = 0.35;       // a dart on a LIT window turns it off
const STAR_CHANCE = 0.02;             // a dart on empty sky leaves a star
const STAR_COVERAGE = 0.004;          // most of the canvas that may be stars
const TWINKLE_CHANCE = 0.5;           // a dart on a star changes its shade
const BEACON_PERIOD = 1.6;            // seconds for one on/off beacon cycle
const METEOR_SPEED = 90;              // cells per second
const METEOR_TRAIL = 9;               // cells of glowing tail

/* ---- small helpers ------------------------------------------------------ */

const rand = (lo, hi) => lo + Math.random() * (hi - lo);
const randInt = (lo, hi) => Math.floor(rand(lo, hi + 1)); // inclusive
const pick = (list) => list[Math.floor(Math.random() * list.length)];

/*
  Read one option by key, using the settings table for its default and
  limits. Values arrive as strings from the URL or numbers from saved
  settings; anything missing, unparseable or out of range is corrected here
  so the rest of the module can trust what it gets.
*/
function read(options, key) {
  const def = settings.find((s) => s.key === key);
  const v = parseFloat(options[key]);
  if (!Number.isFinite(v)) return def.default;
  if (def.type === 'toggle') return v ? 1 : 0;
  return Math.min(def.max, Math.max(def.min, v));
}

/* ---- city generation ---------------------------------------------------- */

/*
  Scatter `count` buildings at random positions along the ground. Buildings
  are allowed to overlap; where they do, the taller one is in front. That
  overlap is what makes the result read as a skyline with depth rather than
  a neat row of boxes, and it also leaves natural gaps of open sky.

  Returns two per-column arrays, each W long:

    roof[x]   the y of the first building cell in column x. y grows
              downward, so a SMALLER roof value is a TALLER building.
              Equals H where there is no building.
    left[x]   the left edge of the building that owns column x. Windows are
              spaced relative to their own building's left edge, so each
              building gets a clean one-cell dark margin down both sides
              instead of sharing one global window grid.
*/
function generateCity(W, H, maxHeightFraction, count) {
  const roof = new Int16Array(W).fill(H);
  const left = new Int16Array(W);
  const centre = W / 2;

  /* Claim columns x0 .. x0+width-1 for a block whose roof is at `top`,
     but only where it is taller than whatever already stands there. */
  function stamp(x0, width, top) {
    for (let c = Math.max(0, x0); c < Math.min(W, x0 + width); c++) {
      if (top < roof[c]) { roof[c] = top; left[c] = x0; }
    }
  }

  for (let n = 0; n < count; n++) {
    // Odd widths only: windows sit on odd offsets (1, 3, 5...), so an odd
    // width leaves a dark column at both edges.
    const width = randInt(5, 17) * 2 + 1;
    // May start off-canvas, so buildings can be cut off by the screen edge.
    const x = randInt(-Math.floor(width / 2), W - Math.ceil(width / 2));

    /*
      Height. Two things shape the skyline:
        - rand()^1.6 skews heights toward short, with the occasional tower,
          which reads as a city far better than uniform random heights;
        - a "downtown" bias makes towers likelier near the middle.
    */
    const downtown = 1 - 0.55 * Math.abs(x + width / 2 - centre) / centre;
    const fraction = 0.08 + (maxHeightFraction - 0.08) * Math.random() ** 1.6 * downtown;
    const height = Math.max(6, Math.round(H * fraction));
    const top = H - height;
    stamp(x, width, top);

    // Some taller buildings get a narrower upper tier (a "setback"), the
    // stepped silhouette of pre-war skyscrapers.
    if (height > H * 0.25 && width >= 15 && Math.random() < 0.5) {
      const inset = randInt(1, 2) * 2;               // even, keeps the tier's width odd
      const tierTop = top - Math.round(height * rand(0.12, 0.3));
      stamp(x + inset, width - inset * 2, tierTop);
    }
  }
  return { roof, left };
}

/* ---- the screensaver ---------------------------------------------------- */

export function create(canvas, options) {
  const px = read(options, 'px');
  const maxHeightFraction = read(options, 'height') / 100;
  const speed = read(options, 'speed');
  const starDensity = read(options, 'stars');
  const meteorsPerMinute = read(options, 'meteors');
  const flasher = read(options, 'flasher') === 1;
  const lifetime = read(options, 'minutes') * 60;

  // The canvas's own box, not the window: the setup page shows this
  // screensaver in a small preview frame.
  const W = Math.max(40, Math.floor(canvas.clientWidth / px));
  const H = Math.max(30, Math.floor(canvas.clientHeight / px));
  canvas.width = W;    // setting width/height also wipes the canvas to
  canvas.height = H;   // transparent, i.e. the black page behind it

  const ctx = canvas.getContext('2d');
  const buildingCount = Math.round(W / CELLS_PER_BUILDING * read(options, 'buildings') / 100);
  const { roof, left } = generateCity(W, H, maxHeightFraction, buildingCount);

  /*
    The picture lives on the canvas itself - we never clear and redraw it.
    These two arrays are the model behind it, one byte per cell:
      lit[i]   1 if the window at cell i is on
      star[i]  star brightness 0..4 (an index into STAR_SHADES)
    The star array exists so a meteor passing over a star can put it back.
  */
  const lit = new Uint8Array(W * H);
  const star = new Uint8Array(W * H);

  // Without a ceiling the sky would slowly fill solid with stars, because
  // (unlike windows) stars never switch off. Once the cap is reached the sky
  // stops gaining stars and only twinkles.
  const maxStars = Math.round(W * H * STAR_COVERAGE * starDensity);
  let starCount = 0;

  function plot(x, y, colour) {
    ctx.fillStyle = colour;
    ctx.fillRect(x, y, 1, 1);
  }

  /* Is (x, y) a window position? Assumes the cell is already inside a building. */
  function isWindow(x, y) {
    // Odd columns counted from the building's own left edge, and odd rows
    // counted up from the ground: lights on a 2-cell grid with dark between.
    // The bottom row (H-1) is therefore always dark and acts as the street.
    return (x - left[x]) % 2 === 1 && (H - 1 - y) % 2 === 1;
  }

  /* ---- the beacon: a red aircraft warning light on the tallest tower ---- */

  let beaconX = 0;
  for (let x = 1; x < W; x++) if (roof[x] < roof[beaconX]) beaconX = x;
  // beaconX is the tower's leftmost column; nudge it in to the middle of
  // that roof level, and lift it a few cells as if on an unseen mast.
  let span = 0;
  while (beaconX + span < W && roof[beaconX + span] === roof[beaconX]) span++;
  beaconX += Math.floor(span / 2);
  const beaconY = Math.max(0, roof[beaconX] - 4);
  let beaconOn = false;

  /* ---- shooting stars --------------------------------------------------- */

  let meteor = null;                    // { x, y, dx, dy, life, trail }
  let meteorCountdown = nextMeteorDelay();

  function nextMeteorDelay() {
    if (meteorsPerMinute <= 0) return Infinity;
    const mean = 60 / meteorsPerMinute;
    return rand(0.4, 1.6) * mean;       // irregular, but averaging `mean`
  }

  function launchMeteor() {
    const dir = Math.random() < 0.5 ? 1 : -1;      // heading right or left
    const angle = rand(0.2, 0.7);                  // radians below horizontal
    meteor = {
      x: rand(W * 0.1, W * 0.9),
      y: rand(0, H * 0.3),
      dx: Math.cos(angle) * dir * METEOR_SPEED,
      dy: Math.sin(angle) * METEOR_SPEED,
      life: rand(0.25, 0.7),                       // seconds of flight
      trail: [],
    };
  }

  /* Put back whatever the sky held at a cell before the meteor crossed it. */
  function restoreSky(x, y) {
    plot(x, y, STAR_SHADES[star[y * W + x]]);
  }

  function stepMeteor(dt) {
    meteor.life -= dt;

    // Move in whole-cell steps so a fast meteor leaves no gaps in its trail.
    const steps = Math.max(1, Math.round(METEOR_SPEED * dt));
    for (let s = 0; s < steps; s++) {
      meteor.x += meteor.dx / METEOR_SPEED;
      meteor.y += meteor.dy / METEOR_SPEED;
      const cx = Math.round(meteor.x);
      const cy = Math.round(meteor.y);

      // Burn out on leaving the canvas or passing behind a building.
      const gone = cx < 0 || cx >= W || cy < 0 || cy >= roof[cx] || meteor.life <= 0;
      if (gone) {
        for (const [tx, ty] of meteor.trail) restoreSky(tx, ty);
        meteor = null;
        meteorCountdown = nextMeteorDelay();
        return;
      }

      meteor.trail.push([cx, cy]);
      if (meteor.trail.length > METEOR_TRAIL) {
        const [tx, ty] = meteor.trail.shift();
        restoreSky(tx, ty);
      }
    }

    // Repaint the trail: white at the head, fading toward the tail.
    const n = meteor.trail.length;
    for (let i = 0; i < n; i++) {
      const [tx, ty] = meteor.trail[i];
      const glow = Math.round(60 + 195 * ((i + 1) / n));
      plot(tx, ty, `rgb(${glow},${glow},${glow})`);
    }
  }

  /* ---- one dart --------------------------------------------------------- */

  function throwDart() {
    const x = Math.floor(Math.random() * W);
    const y = Math.floor(Math.random() * H);
    const i = y * W + x;

    if (y >= roof[x]) {
      // Inside a building: only window positions can change.
      if (!isWindow(x, y)) return;
      if (!lit[i]) {
        lit[i] = 1;
        plot(x, y, pick(WINDOW_COLOURS));
      } else if (Math.random() < WINDOW_OFF_CHANCE) {
        // Lights going off as well as on is what keeps a finished skyline
        // alive: it settles at roughly 3 in 4 windows lit and keeps
        // shimmering instead of filling solid and freezing.
        lit[i] = 0;
        plot(x, y, BLACK);
      }
      return;
    }

    // Open sky.
    if (star[i]) {
      if (Math.random() < TWINKLE_CHANCE) {
        star[i] = randInt(1, STAR_SHADES.length - 1);
        plot(x, y, STAR_SHADES[star[i]]);
      }
    } else if (starCount < maxStars && Math.random() < STAR_CHANCE) {
      starCount++;
      // Bias toward dim stars: a sky of uniformly bright dots looks fake.
      star[i] = 1 + Math.floor(Math.random() ** 2 * (STAR_SHADES.length - 1));
      plot(x, y, STAR_SHADES[star[i]]);
    }
  }

  /*
    ?prefill=1 throws several minutes' worth of darts immediately, so the
    city appears already formed. The setup page's preview uses it: when you
    drag the "Building height" slider you want to see the result now, not in
    four minutes.
  */
  if (options.prefill) {
    for (let n = W * H * 1.5; n > 0; n--) throwDart();
  }

  /* ---- per-frame update ------------------------------------------------- */

  let age = 0;        // seconds this city has existed
  let dartDebt = 0;   // fractional darts carried between frames

  const scene = {
    done: false,

    frame(dt) {
      age += dt;
      if (age > lifetime) { scene.done = true; return; }

      // Darts. The rate is per cell so the skyline takes the same time to
      // appear on a phone as on a 4K monitor. The fractional remainder is
      // carried over, otherwise low rates would round down to zero forever.
      dartDebt += W * H * DARTS_PER_CELL_PER_SEC * speed * dt;
      while (dartDebt >= 1) { throwDart(); dartDebt -= 1; }

      // Shooting stars.
      if (meteor) {
        stepMeteor(dt);
      } else if ((meteorCountdown -= dt) <= 0) {
        launchMeteor();
      }

      // Beacon: on for the first third of each cycle. Only touch the canvas
      // when the state actually flips.
      const on = flasher && (age % BEACON_PERIOD) < BEACON_PERIOD / 3;
      if (on !== beaconOn) {
        beaconOn = on;
        plot(beaconX, beaconY, on ? '#ff2a1a' : BLACK);
      }
    },
  };
  return scene;
}
