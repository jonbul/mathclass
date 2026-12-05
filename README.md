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

## Run
```sh
cp deploy/example.env.example .state/qa.env   # fill in values
ops/deploy.sh qa        # or: ops/deploy.sh release
```
