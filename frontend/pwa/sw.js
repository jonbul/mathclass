/* MathClass service worker (cycle 18). Hand-written, no dependencies, classic script.
 *
 * Rules (see frontend/README.md "Service worker"):
 *  - /api/* and anything not same-origin GET is never touched (no respondWith → plain network).
 *    API responses and user data are never cached.
 *  - Navigations: network first; only when the network fails, the precached app shell (cycle 41:
 *    the app opens offline for offline practice), else the offline page. HTML is never served
 *    from the cache while online, so a new deploy is always picked up.
 *  - /assets/* (content-hashed, immutable): cache first.
 *  - Other precached static files (offline page, icons, theme script): network first, cache fallback.
 *  - One cache per build ("mathclass-<version>"); activate deletes every other "mathclass-" cache.
 *  - A new version waits until the page asks for it (toast → SKIP_WAITING): no forced reloads.
 *
 * The build (vite.config.ts, pwaPlugin) replaces the BUILD marker below with the real version and
 * the list of hashed files. Tests evaluate this exact file (tests/cycle18-pwa.spec.ts).
 */
/* eslint-disable no-restricted-globals */
'use strict'

var BUILD = /*@MC_BUILD@*/ { version: 'dev', assets: [] }

var CACHE_PREFIX = 'mathclass-'
var CACHE_NAME = CACHE_PREFIX + BUILD.version
var OFFLINE_URL = '/offline.html'
/** The app shell served to navigations with no connection (cycle 41). */
var SHELL_URL = '/index.html'
/** Unhashed files needed by the offline page, plus the app shell. Kept small on purpose. */
var STATIC_FILES = ['/index.html', OFFLINE_URL, '/offline.css', '/offline.js', '/icons/icon-192.png', '/favicon.svg', '/theme-init.js']
/** Never handled by the worker, even though they are same-origin static files. */
var BYPASS_PATHS = ['/sw.js', '/sw-kill.js', '/manifest.webmanifest', '/.well-known/assetlinks.json']

function precacheList(build) {
  var seen = {}
  var out = []
  STATIC_FILES.concat(build.assets || []).forEach(function (u) {
    if (!seen[u]) {
      seen[u] = true
      out.push(u)
    }
  })
  return out
}

/** /api, /api/, /api/… (not /apiary). */
function isApiPath(pathname) {
  return pathname === '/api' || pathname.indexOf('/api/') === 0
}

/**
 * How to answer a request: 'none' (do not call respondWith: the browser goes to the network),
 * 'navigate' (network first, offline page on failure), 'cache-first' or 'network-first'.
 */
function strategyFor(req, origin) {
  var url
  try {
    url = new URL(req.url)
  } catch (e) {
    return 'none'
  }
  if (req.method !== 'GET') return 'none'
  if (url.origin !== origin) return 'none'
  if (isApiPath(url.pathname)) return 'none'
  if (BYPASS_PATHS.indexOf(url.pathname) >= 0) return 'none'
  if (req.mode === 'navigate') return 'navigate'
  if (url.search) return 'none'
  if (url.pathname.indexOf('/assets/') === 0) return 'cache-first'
  if (STATIC_FILES.indexOf(url.pathname) >= 0) return 'network-first'
  return 'none'
}

/** Our caches that belong to another build (other apps' caches on the origin are left alone). */
function cachesToDelete(keys, current) {
  return keys.filter(function (k) {
    return k.indexOf(CACHE_PREFIX) === 0 && k !== current
  })
}

/** Only complete, same-origin, successful responses go into the cache. */
function isCacheable(res) {
  return !!res && res.status === 200 && res.type === 'basic'
}

/**
 * Navigation: the network answer as is (even 404/500: the server is reachable). When fetch fails
 * (no connection), the precached app shell (cycle 41: the app opens offline and offers offline
 * practice), else the offline page.
 */
function networkFirstNavigation(request, fetchFn, cacheMatch) {
  return fetchFn(request).catch(function () {
    return cacheMatch(SHELL_URL).then(function (shell) {
      if (shell) return shell
      return cacheMatch(OFFLINE_URL).then(function (r) {
        return r || Response.error()
      })
    })
  })
}

function cacheFirst(request, fetchFn, cacheMatch, cachePut) {
  return cacheMatch(request).then(function (hit) {
    if (hit) return hit
    return fetchFn(request).then(function (res) {
      if (isCacheable(res)) cachePut(request, res.clone())
      return res
    })
  })
}

function networkFirst(request, fetchFn, cacheMatch) {
  return fetchFn(request).catch(function () {
    return cacheMatch(request).then(function (r) {
      return r || Response.error()
    })
  })
}

if (typeof ServiceWorkerGlobalScope !== 'undefined' && self instanceof ServiceWorkerGlobalScope) {
  var openCache = function () {
    return caches.open(CACHE_NAME)
  }
  var match = function (req) {
    return openCache().then(function (c) {
      return c.match(req)
    })
  }
  var put = function (req, res) {
    return openCache()
      .then(function (c) {
        return c.put(req, res)
      })
      .catch(function () {})
  }

  self.addEventListener('install', function (event) {
    // Atomic: if one file fails, the install fails and the old version keeps working.
    // No skipWaiting() here: the page decides when to switch (update toast).
    event.waitUntil(
      openCache().then(function (c) {
        return c.addAll(
          precacheList(BUILD).map(function (u) {
            return new Request(u, { cache: 'no-cache' })
          }),
        )
      }),
    )
  })

  self.addEventListener('activate', function (event) {
    event.waitUntil(
      caches
        .keys()
        .then(function (keys) {
          return Promise.all(
            cachesToDelete(keys, CACHE_NAME).map(function (k) {
              return caches.delete(k)
            }),
          )
        })
        .then(function () {
          return self.clients.claim()
        }),
    )
  })

  self.addEventListener('message', function (event) {
    if (event.data && event.data.type === 'SKIP_WAITING') self.skipWaiting()
  })

  self.addEventListener('fetch', function (event) {
    var req = event.request
    var s = strategyFor(req, self.location.origin)
    if (s === 'navigate') event.respondWith(networkFirstNavigation(req, fetch, match))
    else if (s === 'cache-first') event.respondWith(cacheFirst(req, fetch, match, put))
    else if (s === 'network-first') event.respondWith(networkFirst(req, fetch, match))
    // 'none': no respondWith → the browser handles it (network only, never cached here).
  })
}
