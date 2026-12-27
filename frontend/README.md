# MathClass frontend

Vue 3 + Vite + TypeScript. `npm run dev`, `npm run type-check`, `npm test`, `npm run build`.
The Docker image (`Dockerfile`) builds the app and serves it with nginx (`nginx.conf`,
`security-headers.conf`).

## Installable web app (PWA, cycle 18)

- `public/manifest.webmanifest`: start `/learn`, standalone, theme colours, icons in `public/icons/`.
  The icons are rendered from the original artwork in `android-assets/icon.svg` by
  `scripts/pwa-icons.mjs` (see its header) and committed.
- "Install app" card in the profile (`src/components/InstallAppCard.vue`, rules in `src/pwa/install.ts`):
  a button when the browser fires `beforeinstallprompt`, the "Share → Add to Home Screen" hint on iOS
  Safari only, nothing inside the Android app or when already running installed.

## Service worker

Source: `pwa/sw.js` (hand-written, classic script, no dependencies). The build plugin
`pwa/vite-plugin.ts` writes `dist/sw.js` with this build's version and its hashed `/assets/` files, and
copies the web offline page (`pwa/offline.*`) and the kill switch (`pwa/sw-kill.js`) into `dist/`.
Registration and the update flow: `src/pwa/register.ts`; toast: `src/components/UpdateToast.vue`.

What it does:

| request                                   | handling                                                   |
|-------------------------------------------|------------------------------------------------------------|
| `/api`, `/api/*` (any method)             | **not touched** — straight to the network, never cached     |
| non-GET, other origins, `/sw.js`, `/sw-kill.js`, `/manifest.webmanifest`, `/.well-known/assetlinks.json` | not touched                  |
| page navigations                          | network first; the offline page **only** if the fetch fails |
| `/assets/*` (content-hashed)              | cache first                                                |
| offline page files, `/favicon.svg`, `/theme-init.js`, `/icons/icon-192.png`, `/index.html` | network first, cache fallback |

- Precache on install: `/index.html`, the offline page and its files, plus all hashed assets of the
  build. One cache per build, `mathclass-<version>` (hash of the worker and every precached file);
  `activate` deletes every other `mathclass-*` cache.
- HTML is never served from the cache while the network works, so a deploy is always picked up and a
  stale shell can never trap anyone.
- Updates: the browser re-checks `/sw.js` on navigations (nginx `Cache-Control: no-cache`, registration
  with `updateViaCache: 'none'`) and when a tab becomes visible again (at most every 30 min). A new
  worker installs and **waits**; the page shows "New version available — Reload". Only that click sends
  `SKIP_WAITING`; the page reloads once the new worker controls it. Never a forced reload.
- Not registered in `npm run dev`, on insecure origins, or inside the Android app (Capacitor has its own
  offline page).

### Languages (cycle 42)

Each language (`src/i18n/locales/<lang>.ts`) is its own build file. A visit downloads only the one in use:
`main.ts` waits for it before mounting; the others load when picked (`switchLocale` in `src/i18n/index.ts`).
If that download fails, the current language stays and `LangToast.vue` says so. The worker precaches all of
them with the other assets, so every language works offline once it is installed. The unit tests load all five
in `tests/setup.ts`. Never import a language statically from `src/`: it would go back into the main file.

### Kill switch

If a deployed worker ever misbehaves, every client can be freed:

1. **Immediately, no rebuild** — make the server answer `/sw.js` with the kill switch, which ships in
   every build as `/sw-kill.js`:

   ```sh
   docker exec <web-container> cp /usr/share/nginx/html/sw-kill.js /usr/share/nginx/html/sw.js
   ```

2. **Permanently** — build with the switch on; `dist/sw.js` is then the kill switch and the app
   unregisters every worker and deletes the `mathclass-*` caches instead of registering:

   ```sh
   docker build --build-arg MC_SW_KILL=1 frontend/      # or MC_SW_KILL=1 npm run build
   ```

How it recovers each client: on its next visit (or tab focus check) the browser fetches `/sw.js`
uncached, sees new bytes and installs it. The kill switch calls `skipWaiting()`, so the tabs the old
worker controlled move to it; it has **no fetch handler**, so from that moment every request of every
open tab goes to the network (it does not `claim()` pages that had no worker);
it deletes all `mathclass-*` caches and unregisters itself. Open tabs get the "Reload" toast instead of
a forced reload. If a normal build keeps registering `/sw.js` while it is the kill switch, each visit
just repeats these harmless steps (no reload loop). Undo: redeploy a normal build.
