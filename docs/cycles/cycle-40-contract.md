# Cycle 40 — backend contract for the Frontend ("Avatar & cosmetics")

Full contract: docs/API.md → "Avatar & cosmetics (since cycle 40)". Summary:

```ts
type Avatar = {
  face: 'tone_1' | 'tone_2' | 'tone_3' | 'tone_4' | 'tone_5' | 'tone_6'          // lightest → deepest
  hair: 'none' | 'short' | 'curly' | 'long' | 'ponytail' | 'bun' | 'afro' | 'spiky'
  hair_color: 'black' | 'brown' | 'chestnut' | 'blonde' | 'ginger' | 'grey' | 'blue' | 'pink'
  eyes: 'round' | 'happy' | 'wink' | 'sleepy' | 'sparkle'
  mouth: 'smile' | 'grin' | 'open' | 'tongue' | 'calm'
  accessory: 'none' | 'glasses' | 'sunglasses' | 'bow' | 'cap' | 'flower'
           | 'headphones' | 'crown' | 'star_clip'                                 // last 3 locked
  background: 'sky' | 'mint' | 'sun' | 'peach' | 'lilac' | 'rose' | 'ocean' | 'night'
            | `planet_${WorldKey}`                                                 // 16, locked
  frame: 'none' | 'gold'                                                           // gold locked
}
type Condition =
  | { kind: 'worlds_completed'; target: 3 }      // crown       "Finish 3 worlds"
  | { kind: 'streak'; target: 7 }                // star_clip   "Reach a 7-day streak"
  | { kind: 'badges'; target: 10 }               // headphones  "Earn 10 badges"
  | { kind: 'world_completed'; world_key: string } // planet_<world_key> "Complete <world>"
  | { kind: 'level'; target: 10 }                // gold frame  "Reach level 10"
type PartOut = { id: string; unlocked: boolean; condition: Condition | null;
                 progress: { current: number; target: number } | null }
```
Planet ids (curriculum order): planet_numbers, planet_addition_subtraction,
planet_multiplication_division, planet_fractions_decimals, planet_percent_ratio,
planet_integers_powers, planet_algebra_1, planet_geometry, planet_algebra_2, planet_trigonometry,
planet_calculus, planet_statistics, planet_coordinates, planet_exp_log, planet_adv_calculus,
planet_logic_matrices.

- Unlocks follow earned badges: crown = 3 `world_complete_*` badges; star_clip = `streak_7`;
  headphones = 10 badges of any kind; `planet_<world>` = that world's `world_complete_<n>`;
  gold frame = `level_10`. Never lost.
- Default: always a concrete `Avatar` in responses (never null). New players get a random free
  avatar at registration; existing players a deterministic one derived from their id (free parts,
  `frame: none`). `PATCH /api/me {"avatar": null}` → back to the id default.
- `avatar: Avatar` is added to: every `{user}`; leaderboard `entries[]`; `Friend`,
  `IncomingRequest`, `OutgoingRequest`; `Duel.friend` and `DuelStats.head_to_head[]`; teacher
  roster `Pupil`. Class preview `shared` gains `"avatar"`.
- `GET /api/me/avatar-parts` → `{avatar, categories: [{key, parts: PartOut[]}]}` (categories in
  the order face, hair, hair_color, eyes, mouth, accessory, background, frame).
- `PATCH /api/me {"avatar": Avatar | null}` → `{user, …}`. 400 `validation_error` with message
  exactly `AVATAR_PART_UNKNOWN` (id not in that category) or `AVATAR_PART_LOCKED`; bad shape
  (missing/extra field, non-string) → the usual "Invalid request body: …".
- Session finish (practice + mistakes) gains `new_cosmetics: string[]` (part ids, usually `[]`),
  each unlock announced exactly once → one "New look unlocked!" toast.
- Export gains `avatar: {avatar, is_default, unlocked: [{id, announced_at}]}`; delete removes it.
- Unknown part id from a newer server → draw that category's first part.
