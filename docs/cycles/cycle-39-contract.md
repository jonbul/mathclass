# Cycle 39 — backend contract for the Frontend ("In real life")

Full contract: docs/API.md → "Lessons" (`real_life`, `real_life_icon`). Summary:

## `GET /api/skills/{id}/lesson` gains two fields (always present, all 90 lessons)
```ts
type RealLife = {
  text: L10n                                   // 1–3 sentences, 20–320 chars per language
  example: { question: L10n; answer: L10n } | null   // a tiny "try it"; usually 1 per lesson
}
type RealLifeIcon =
  | 'shopping' | 'cooking' | 'sport' | 'travel' | 'time' | 'building' | 'games' | 'tech'
  | 'science' | 'nature' | 'music' | 'health' | 'jobs' | 'weather' | 'money' | 'space'

interface Lesson {
  // … existing fields …
  real_life?: RealLife[]        // 1 or 2 items; missing in responses of an older server
  real_life_icon?: RealLifeIcon // a client meeting an unknown key shows 💡
}
```
Suggested emoji: shopping 🛒, cooking 🍳, sport ⚽, travel 🧭, time ⏰, building 🏗️,
games 🎲, tech 💻, science 🔬, nature 🌱, music 🎵, health 🩺, jobs 👷, weather 🌦️,
money 💶, space 🚀.

- `text`, `question` and `answer` are plain prose (locale decimal comma in es/eu/ca/gl, no
  practice notation, no `^` powers): render as text.
- `answer` is a full phrase ("450 g of flour"): show it only after "Show answer" is pressed
  (accessible disclosure: a button with `aria-expanded` / `aria-controls`).
- Example: `add_within_100` →
  ```json
  "real_life": [{"text": {"en": "…", "es": "…", "eu": "…", "ca": "…", "gl": "…"},
                 "example": {"question": {…}, "answer": {…}}}],
  "real_life_icon": "sport"
  ```

## Content-update notice
Not added: the content-updates list only knows `kind: "world" | "skills"` (each notice is tied
to a world or skills, "Take me there" and the "New" badges come from them). A non-skill notice
would need a new kind that old clients do not handle, so per the spec it is skipped.
