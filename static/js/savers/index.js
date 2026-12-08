/*
  The list of screensavers.

  Both the host (main.js) and the setup page (setup.js) need to know which
  screensavers exist, so the list lives here rather than in either of them.

  Each entry is a function returning a dynamic import, so a screensaver's
  code is only downloaded when it is actually chosen.

  TO ADD A SCREENSAVER: create js/savers/<name>.js and add one line here.
*/
export const SAVERS = {
  skyline: { title: 'Skyline', load: () => import('./skyline.js') },
};

export const DEFAULT_SAVER = 'skyline';

/* Resolve a name from the URL to one that really exists. */
export function resolveSaver(name) {
  return name in SAVERS ? name : DEFAULT_SAVER;
}
