# Cycle 18 — Installable web app (PWA)

Branch `cycle-18-pwa`. Frontend-only cycle (plus nginx headers). All text in en, es, eu, ca, gl.
Unit tests for everything. No backend changes expected.

## Goals
- Install MathClass from the browser on Android/iOS/desktop (Add to Home Screen), opening full
  screen with the app icon and theme colours — useful for iPhone users who can't use the APK.
- Faster repeat loads: cache the app shell and hashed static assets.
- Friendly offline page in the user's language when there is no connection (same spirit as the
  Android shell's offline page), with a retry button. The app needs the internet to play; never
  cache API responses or anything user-specific.

## Requirements
- `manifest.webmanifest`: name/short_name "MathClass", start_url `/learn`, scope `/`,
  display `standalone`, theme/background colours for light (and `theme_color` media-aware if
  supported), icons 192/512 + maskable, reusing the original icon artwork from
  `frontend/android-assets/` (generate PNGs at build or commit them; keep them original).
- Service worker (hand-written, small, no third-party CDN; a well-known build plugin is OK if it
  emits a self-hosted SW and passes CSP): precache index.html + hashed assets of the current build;
  navigation requests network-first with offline fallback page; `/api/*` NEVER cached
  (network-only); versioned cache names, old caches deleted on activate; update flow: when a new
  version is waiting, show a small "New version available — Reload" toast (no forced reloads
  mid-practice).
- nginx: serve `sw.js` and the manifest with `Cache-Control: no-cache`, correct MIME types; CSP
  allows the SW (`worker-src 'self'`, `manifest-src 'self'`) without loosening anything else.
- Install prompt: a discreet "Install app" button in the profile/menu when the browser offers
  `beforeinstallprompt`; iOS hint ("Share → Add to Home Screen") on iOS Safari only. Hidden inside
  the Android app (Capacitor) and when already installed (display-mode standalone).
- Privacy page: mention the service worker cache (only app files, no personal data) — keep the
  "only these storage keys" test honest.
- Tests: manifest fields; SW logic (pure functions: which requests are cached vs network-only,
  cache cleanup, offline fallback); install button visibility rules; update toast; nginx headers
  test (config text). Playwright: Lighthouse-like checks — manifest valid, SW registers, offline
  navigation shows the offline page, API never served from cache, CSP clean, 390px + desktop,
  light + dark.
