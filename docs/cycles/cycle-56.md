# Cycle 56: security check (2026-12-30)

- npm and Rust packages updated to versions at least a week old. Left for later, too new: minimatch 11.0.25+ and tar 8.2.1+
  (moderate and low; only in build and test tools), tokio 1.55.
- RustSec / OSV: `rsa` and `libsqlite3-sys` are in the lock file but not in the build; `chrono` is marked unmaintained (no known flaw).
- Images: web and api without fixable high or critical findings; Postgres' are in `gosu`, only used at start.
- Logs of a week: only bots asking for files that don't exist (they get the app's page); no failed logins.
