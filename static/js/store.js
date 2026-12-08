/*
  Saved settings.

  Settings live in the browser's localStorage, one JSON object per
  screensaver, under a key like "retrosaver.skyline". There is no server and
  no database: localStorage is per-browser and per-origin, which is exactly
  the scope a screensaver's preferences should have.

  The setup page writes here; the host reads here. Because both pages are
  served from the same origin they see the same storage, which is also how
  the setup page's preview frame picks up a slider change.
*/

const keyFor = (saver) => `retrosaver.${saver}`;

/* Saved settings for one screensaver, or {} if none (or if unreadable). */
export function loadSettings(saver) {
  try {
    return JSON.parse(localStorage.getItem(keyFor(saver))) || {};
  } catch {
    // Corrupt JSON, or storage blocked (private browsing in some browsers).
    // Falling back to defaults beats a blank screen.
    return {};
  }
}

export function saveSettings(saver, values) {
  try {
    localStorage.setItem(keyFor(saver), JSON.stringify(values));
  } catch {
    /* Storage unavailable: settings just won't persist. */
  }
}

export function clearSettings(saver) {
  try {
    localStorage.removeItem(keyFor(saver));
  } catch {
    /* nothing to clear */
  }
}
