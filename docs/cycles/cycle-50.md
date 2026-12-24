# Cycle 50: security audit

Owner request, 2026-12-24.

- **Login**: `RATE_LIMIT_LOGIN_FAILURES` (100 failed logins per address in 10 minutes, any login
  name) next to the old limit per address and name; correct logins are taken back. At most 4
  Argon2 jobs run at once (`auth::MAX_PASSWORD_JOBS`).
- **Dependencies**: `cargo audit` and `npm audit` clean, except crates that are only in
  `Cargo.lock` and never compiled (`rsa`, `libsqlite3-sys`, optional parts of sqlx) and the
  notice that `chrono` is unmaintained. Versions younger than 7 days are skipped.
- **Images**: Debian trixie without curl, system packages updated weekly (`SECURITY_WEEK`), newest
  base images on every deploy when Docker Hub allows it. The API has no Linux capabilities.
- **CI**: actions pinned to commits, read-only token (except the APK release), no install scripts.
- **Reviewed, no change needed**: ownership filters of every per-user route, admin and teacher
  gates, SQL (always bound parameters), cookies, response headers, secrets in the git history.
