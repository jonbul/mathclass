/* MathClass service worker KILL SWITCH (cycle 18).
 *
 * Emergency use only: serve this file as /sw.js (see frontend/README.md "Service worker → Kill switch").
 * Browsers re-check /sw.js on every navigation (nginx: Cache-Control no-cache, registration with
 * updateViaCache 'none'), byte-compare it, install this one and:
 *   1. take over at once (skipWaiting) — tabs controlled by the old worker move to this one, which has
 *      NO fetch handler, so every request of every open tab goes straight to the network from then on
 *      (no clients.claim(): pages that have no worker must stay without one);
 *   2. delete all "mathclass-" caches;
 *   3. unregister itself, so the next load runs with no service worker at all.
 * It never reloads pages (no forced reloads mid-practice, and no reload loops if the page registers
 * /sw.js again: that just repeats these harmless steps).
 */
'use strict'

self.addEventListener('install', function () {
  self.skipWaiting()
})

self.addEventListener('activate', function (event) {
  event.waitUntil(
    caches
      .keys()
      .then(function (keys) {
        return Promise.all(
          keys
            .filter(function (k) {
              return k.indexOf('mathclass-') === 0
            })
            .map(function (k) {
              return caches.delete(k)
            }),
        )
      })
      .then(function () {
        return self.registration.unregister()
      }),
  )
})
