# Cycle 47: Android app at the new address, admin password reset

Both are owner requests.

## A. Android app
Since 2026-12-23 MathClass is also at https://mathclass.jaes.app (the server's nginx passes it to the
same web container). `jonbul.ddns.net:10000` works until June 2027.

- The APK opens the new address and is signed with a permanent key (GitHub secrets `ANDROID_*`), so
  later versions install over it. The app id does not change. (Config done by the manager.)
- Inside the OLD app only (native app and host `jonbul.ddns.net`) a notice asks to move: connect so
  offline play is sent, download the new app, uninstall the old one, install, log in; progress is
  kept. With a download button. It can be closed and comes back in the next visit, and never covers a
  question in progress. If there is offline play not sent yet, it says so first.
- The website and the new app never show it.

## B. Admin: reset a user's password
- In the administrator area: one text box (email or username) and a button. A confirmation shows whose
  password will be reset (username only). Then a temporary password is shown ONCE, with a copy button
  and the text "valid for 72 hours".
- The next login with it works, and the user must choose a new password before anything else (the
  existing `must_change_password` rule, enforced by the API). After changing it, everything is normal.
- `POST /api/admin/users/reset-password` `{login}` → `{username, temporary_password, expires_at}`.
  Admin only (403), unknown user 404, matches email or username without regard to case exactly like
  login does. Rate limited. An administrator cannot reset their own password there (they have "change
  password"), and other administrators neither: clear message.
- The temporary password is random (at least 60 bits), easy to dictate (no 0/O, 1/l/I), and only its
  hash is stored. It never appears in logs, metrics or errors; the response is `no-store`, and the
  service worker does not cache it. After 72 hours login with it fails like any wrong password; the
  user's own later password never expires. A second reset replaces the first.
- The reset closes all the user's sessions. The log says which administrator reset which user id and
  when, without the password.
- The change-password screen works for this case in five languages, on phones, and in the app; its
  text does not assume the first admin login.

## Rules
Migration is additive and works on the release data. Accounts, progress and friends are untouched.
