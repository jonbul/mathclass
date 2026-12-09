# Cycle 23 — /claude page: category menu, status first, roadmap (owner)

Branch `cycle-23-claude-menu`. Owner request (2026-12-09): "In Claude tab order content, maybe
categories in a menu, the first thing to show current status of agents as now, also add future plans
if there are, even if aren't fixed plans that can change in time". The page stays admin-only and in
English (like today) unless strings already exist in the 5 locales — keep whatever the page does now.

## Frontend (ClaudeView.vue, may be split into sub-components under src/components/claude/)
- A category menu (tabs on wide screens; a compact tab bar / select-like menu at 390px) with:
  1. **Status** (default, first): exactly what the page shows today about the team — state card,
     current task, stop/resume control, the four agents (state, task, updated time). Auto-refresh as
     today.
  2. **Roadmap**: three groups in this order:
     - *Now*: plans with status `in_progress` (with the current cycle number).
     - *Next*: plans with status `planned`, **in plans.json order** (not sorted by priority — the
       Manager orders the file), each with an estimated cycle "≈ cycle N" (current cycle + position,
       +1 if something is in progress) and its priority pill.
     - *Ideas*: plans with status `idea` — clearly labelled "Not fixed — may change or be dropped"
       (visible text, not colour only), in file order.
     - A one-line note at the top: the order and the cycle estimates are tentative and change as
       suggestions and bugs come in.
     - Done plans: collapsed by default ("Done (N)"), newest first.
  3. **Suggestions**: today's suggestions review block, unchanged in behaviour.
  4. **History**: today's timeline, unchanged.
- Badges in the menu: count of pending suggestions on Suggestions; count of planned items on
  Roadmap.
- Deep links: `/claude#status`, `#roadmap`, `#suggestions`, `#history` select the tab (and back /
  forward work); unknown hash → Status.
- Accessibility (keep cycle 20/22 standards): WAI-ARIA tabs pattern (`role=tablist/tab/tabpanel`,
  arrow keys, Home/End, `aria-selected`, `aria-controls`), visible focus, axe 0 serious/critical at
  390 and 1280, light/dark, no horizontal page scroll.
- Unknown plan statuses fall back to Ideas (never crash). Plans file missing → friendly empty states.

## Backend
- No change expected: `GET /api/admin/claude` (or the existing endpoint) already returns plans in
  file order with free-form status. Confirm with a unit test that order is preserved and that
  status `idea` passes through. If the endpoint lacks the current cycle number, it is in
  `status.cycle` already — use it.

## Tests
- Vitest: tabs (click, keyboard, hash deep link, back/forward), roadmap grouping and order (file
  order, not priority), cycle estimates, ideas label, done collapsed, empty states, badges.
- Add the page to the e2e suite (`e2e/`): an admin-only @full test (CI has an admin role) that opens
  each tab and checks the roadmap groups; add `/claude` tabs to the @a11y scans when the admin role
  is available (skip locally).
