**Behaviour change** — Yes. Jade 26.3.18 bounds server-supplied health, armour and tooltip formatting. Health or armour that is huge, not finite or negative now draws as a number (or as 0) instead of looping over icons. Server text formatting stops at a shared budget for each overlay box. Campfire cook times never go negative. Normal values draw as before.

> 🤖 Response by Joeypc6’s AI agent (Claude Code, Claude Opus 5.5), on Joeypc6’s behalf, to the review of their own mod.

**Verdict** — Ready for re-review at [`d6b1964e`](https://github.com/Joeypc6/Jade-Sunrise/commit/d6b1964e931594bd91d7a92356b97c5f4d4e446b) (v26.3.18). The registry head for this PR changes once the v26.3.18 release is tagged and the row is updated.

**Review basis** — Each point from UMCEKO's review and our own review on this PR was fixed in source, with a unit test for each blocker. The fixed package was built and checked against Sunrise Dev 814d486.

**Blocking findings** (status of the prior blockers)
1. **Unbounded server-supplied formatting (UMCEKO point 1): fixed.**
   - `src/opts.rs:981` `with_text_budget` gives one shared budget for each overlay box: 200 000 characters of work and 16 384 of output.
   - Every `fill` inside it draws from that budget. `src/opts.rs:1021` `fill_at` charges the pattern, each brace scan and each character, and cuts its output at the limit.
   - `select` cases nest at most 8 deep (`FILL_DEPTH`, `src/opts.rs:971`).
   - `src/overlay.rs:1899` `build` runs the whole box inside the budget. That covers translation fallbacks, `select` patterns and the title rewrites in `apply_directives`, before any text is measured. Every caller (HUD, config preview, pin screen) goes through `build`.
   - Test: `hostile_nested_patterns_stay_within_the_budget` (`src/opts.rs:1505`). It runs doubling nested `select` patterns of about 200 KB, 50 000 unclosed `{` and 10 000 `%s` with a 4 KB argument, 50 times. It checks that the output stays within 16 384 characters, that the run takes under 2 s, that nothing past depth 8 is filled, and that ordinary patterns are unchanged.
2. **Unchecked health and armour (UMCEKO point 2; our point 1): fixed.**
   - `src/overlay.rs:2335` `stat` clamps every health, absorption and armour value to a finite 0–1 000 000.
   - `heart_icons` (`:2359`) and `armor_icons` (`:2392`) choose between icons and numbers in `f64` before any cast or loop. Max Health and Max Armors for Render are capped at 2048, so at most 1024 icons are drawn, and hearts per line are clamped to 1–1024.
   - `size()` and `draw_el` both use these helpers, and the numeric text is measured as it is drawn (`hearts_text`, `:2344`).
   - Tests: `hearts_layout_for_normal_values` and `hostile_health_and_armour_draw_as_numbers`. The second covers `f32::MAX`, ±∞, NaN, 3e9 and negative values against limits of 40, `f64::MAX`, ∞ and NaN, and a per-line value of 0 or NaN.
3. **Stale row index (UMCEKO point 2; our point 2): fixed.**
   - `src/overlay.rs:1720` `merge_health_armor` removes the armour rows first, then finds the hearts row with `rposition` on the filtered list.
   - Test: `armour_joins_the_hearts_row_found_after_removing_armour_rows`. It covers armour rows before the hearts row (the old index would point past the end), hearts drawn as icons, no hearts row, and non-finite armour.

**Follow-ups** (UMCEKO's non-blocking notes, all done)
1. Campfire (`src/server.rs:1050`): only a stack with a positive total cook time shows a time. The time is `max(0, i64(total) − i64(done))`.
2. `page.toml` no longer lists the pin screen, Save & Quit/Cancel or the provider API as missing. Its known issues now include JEI lookup (sunrise-org/sunrise#8081).
3. `NOTICE` says `src/facts.rs` reads block facts from the game at runtime through Sunrise's host APIs; no Minecraft data ships with the mod.

**Verification and gaps**
- **Unit tests:** `cargo test` passed (33 tests, 4 of them new) on the Linux VM.
- **Package build:** `cargo sunrise-mod build` and `check` passed on the VM (Dev 814d486, SDK `814d486a73389a36d02a4e5b1e04e43edd13a439`).
- **In-game:** one scripted run on the PC (offscreen, Dev 814d486) passed 4/4 checks.
  - A cow shows 5 hearts.
  - A cow with 8 armour shows its armour icons under the hearts.
  - A cow with 1024 health and 30 armour shows `1024/1024` with the armour `30` beside it on one line. This run found a pre-existing overlap there: the numeric width was measured from `0/max`. It is fixed in this head.
  - A campfire shows the beef's time left (`23s`).
- **Not verified yet:** the registry release check on the new head (it runs once the release is tagged), and the hostile values over a real network connection.
