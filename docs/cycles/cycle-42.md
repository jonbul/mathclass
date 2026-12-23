# Cycle 42: Refactor & optimization (owner request, 2026-12-23)

No visible or behaviour change for players. Small, separately testable steps.

## Baseline (main 0390c31, jscpd min 50 tokens / 6 lines, locales excluded)
- Rust 109k lines, 1.6 % duplicated. TypeScript 30k, 1.7 %. CSS 14k, **9.2 %**.
- The duplication is concentrated in the question-playing screens: Daily/Exam 422 lines, Exam/Practice 262,
  QuestionCard/Practice 256, Duel/Exam 208, Daily/Practice 179, Duel/Practice 80, Offline/Practice 79 + 61.
- Main JS file as served: 618 KB, **257 KB** compressed, because it holds all five languages.

## Step 1: load only the language in use
- The main bundle holds no locale messages. The active language and the English fallback (only if really needed: all
  locales are key-complete and tested) load as separate chunks before the app mounts; others load when picked.
- No flash of keys or of the wrong language; a failed language download keeps the current one and tells the player.
- Offline (cycle 41) must still work: the active language is available offline after one online visit, and switching
  language offline to one not downloaded fails gracefully. The Android wrapper bundles everything as before.
- Target: at least 40 % less compressed JS on first load.

## Step 2: one implementation of "playing a question"
- Shared composable(s)/component(s)/styles for what Practice, Daily, Exam, Duel, Offline and the review lists do the
  same way: question card, answer entry and submission, feedback, progress, keyboard handling, leave confirmation,
  review list. Screens keep only what is truly theirs. Prefer plain composition; no configurable mega-component.
- Other clear repeats: LangSwitcher/ThemeSwitcher, OfflineSettingsCard/ProfileView, notice components.

## Proof
- Before/after screenshots of every affected screen and state (320, 412, 1280; light, dark) match pixel for pixel,
  or each difference is explained.
- Existing tests pass with their assertions unchanged (imports/setup may change). New tests for the shared parts and
  the language loading. Report the jscpd and bundle numbers again.

## Not in this cycle
- Backend: 1.6 % spread thin; mostly data tables. Not worth the risk now.
