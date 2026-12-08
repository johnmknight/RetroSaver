/*
  Setup page.

  Generic on purpose: it knows nothing about any one screensaver. It imports
  the chosen module, reads its exported `settings` table, and builds one
  control per entry. Changing a control:

    1. saves the full set of values to localStorage (store.js), and
    2. reloads the preview frame, which is just index.html and therefore
       reads those same saved values the way the real thing does.

  So the preview is not an imitation of the screensaver - it IS the
  screensaver, and what you see is what Start will give you.
*/

import { SAVERS, resolveSaver } from './savers/index.js';
import { loadSettings, saveSettings, clearSettings } from './store.js';

const PREVIEW_DEBOUNCE_MS = 200;

const saverName = resolveSaver(new URLSearchParams(location.search).get('saver'));
const { settings } = await SAVERS[saverName].load();

const form = document.getElementById('controls');
const preview = document.getElementById('preview');

document.getElementById('title').textContent = SAVERS[saverName].title;
document.getElementById('start').href = `index.html?saver=${saverName}`;

/* Current values: each setting's default, overlaid with anything saved. */
let values = currentValues();

function currentValues() {
  const saved = loadSettings(saverName);
  const out = {};
  for (const def of settings) {
    const v = Number(saved[def.key]);
    out[def.key] = saved[def.key] !== undefined && Number.isFinite(v) ? v : def.default;
  }
  return out;
}

/* How a value is shown beside its label, e.g. "62%", "1.5x", "On". */
function display(def, value) {
  if (def.type === 'toggle') return value ? 'On' : 'Off';
  // Show as many decimals as the step has, so 1 reads "1.0" on a 0.1 slider
  // and the number does not change width as you drag.
  const decimals = (String(def.step).split('.')[1] || '').length;
  return value.toFixed(decimals) + (def.unit || '');
}

/* ---- build the controls ------------------------------------------------- */

function buildControls() {
  form.replaceChildren();

  for (const def of settings) {
    const id = `opt-${def.key}`;

    const wrap = document.createElement('div');
    wrap.className = 'control';

    const row = document.createElement('div');
    row.className = 'row';

    const label = document.createElement('label');
    label.htmlFor = id;
    label.textContent = def.label;

    const input = document.createElement('input');
    input.id = id;

    const output = document.createElement('output');
    output.htmlFor = id;
    output.textContent = display(def, values[def.key]);

    if (def.type === 'toggle') {
      // A toggle sits on the label's row, in place of the value readout's
      // usual companion slider.
      input.type = 'checkbox';
      input.checked = Boolean(values[def.key]);
      row.append(label, output, input);
      wrap.append(row);
    } else {
      input.type = 'range';
      input.min = def.min;
      input.max = def.max;
      input.step = def.step;
      input.value = values[def.key];
      row.append(label, output);
      wrap.append(row, input);
    }

    if (def.hint) {
      const hint = document.createElement('p');
      hint.className = 'hint';
      hint.textContent = def.hint;
      wrap.append(hint);
    }

    // "input" fires continuously while a slider is dragged, so the readout
    // tracks the thumb; the expensive part (reloading the preview) is
    // debounced in changed().
    input.addEventListener('input', () => {
      values[def.key] = def.type === 'toggle' ? (input.checked ? 1 : 0) : Number(input.value);
      output.textContent = display(def, values[def.key]);
      changed();
    });

    form.append(wrap);
  }
}

/* ---- save + preview ----------------------------------------------------- */

function reloadPreview() {
  // prefill=1 shows the city already built, so a change is visible at once.
  // The timestamp makes each URL unique, forcing a real reload.
  preview.src = `index.html?saver=${saverName}&preview=1&prefill=1&t=${Date.now()}`;
}

let previewTimer = null;
function changed() {
  saveSettings(saverName, values);
  clearTimeout(previewTimer);
  previewTimer = setTimeout(reloadPreview, PREVIEW_DEBOUNCE_MS);
}

document.getElementById('reset').addEventListener('click', () => {
  clearSettings(saverName);
  values = currentValues();
  buildControls();
  reloadPreview();
});

buildControls();
reloadPreview();
