# MathClass

Learn maths in a gamified way, from counting to calculus — in Basque, Spanish and English.

- **Frontend:** Vue 3 + Vite + TypeScript (`frontend/`), served by nginx over HTTPS
- **Backend:** Rust (Axum + SQLx) + PostgreSQL (`backend/`)
- **Android:** Capacitor WebView shell (planned), APK attached to GitHub releases

Built by a team of Claude agents (Manager, Frontend, Backend, Tester) in continuous improvement
cycles; progress is visible to the admin at `/claude`.

## Docs
- [API contract](docs/API.md)
- [Product plan & curriculum](docs/PLAN.md)
- [Manager runbook / environments](ops/MANAGER.md)

## Session rules
Within one session of any kind (practice, mistakes, exam, duel, daily) no question repeats and no
two consecutive questions share the correct answer (`backend/src/session_rules.rs`, bounded
regeneration). Skills where this is mathematically impossible: none (see
[API contract](docs/API.md#practice-sessions)).

## Run
```sh
cp deploy/example.env.example .state/qa.env   # fill in values
ops/deploy.sh qa        # or: ops/deploy.sh release
```

## Android app (Capacitor shell)
`frontend/android` is a Capacitor WebView shell that loads the live site
(`server.url` in `frontend/capacitor.config.json`), so web changes need no new APK. Offline it shows
the bundled page `frontend/capacitor-www/offline.html` (5 languages). The web build and the Docker
image do not use Capacitor.

- CI: `.github/workflows/android.yml` builds a signed release APK on every push to `main` and
  publishes it as release `apk-<run>` and as the moving release `latest-apk`:
  https://github.com/jonbul/mathclass/releases/download/latest-apk/mathclass.apk
- Signing secrets: `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`,
  `ANDROID_KEY_PASSWORD`. Without them the APK is debug-signed and the release notes say so.
- Links `https://mathclass.jaes.app/live/<CODE>` open in the app (cycle 52): `LiveLink.java` checks them and
  `frontend/public/.well-known/assetlinks.json` names the certificate that signs the APK. With another key, change
  that file too (`apksigner verify --print-certs mathclass.apk`); the workflow compares them.
- Android unit tests: `./gradlew :app:testDebugUnitTest` in `frontend/android` (after the sync).
- Sync after changing the config or `capacitor-www/` (Capacitor 9 needs Node 24):
  `docker run --rm -u 1000:1000 -v $PWD/frontend:/app -w /app -e HOME=/tmp node:24-alpine npx cap sync android`
- Icons: original SVGs in `frontend/android-assets/`; regenerate the PNGs with
  `frontend/scripts/android-icons.mjs` (instructions in the file).
