# Cycle 54: who can join a Live Match, clearly

On the first real match with friends the switch "Let people join without an account" (off, at the bottom of the form)
was missed: everybody who opened the link landed on the login page with no reason given. Approved by the owner:

- **Creating:** a choice, "Anyone with the link" (default; names hidden) or "Only people with an account".
- **Waiting room:** the sharing card says who can join (not while the room is locked).
- **Login from a match link:** says that this match needs an account, and that one can ask for an open match. The same text
  for unknown codes, so it still says nothing about which rooms exist.

The API doesn't change: `guests` missing in `POST /api/live` is still `false`.
