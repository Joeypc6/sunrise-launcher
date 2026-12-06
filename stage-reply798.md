**Behaviour change** — Yes. Iron Furnaces 4.4.20 adds the requested migration: on first start without `config/ironfurnaces-common.toml`, an earlier release's `config/ironfurnaces.toml` is carried into the new file. It also includes the 4.4.19 changes and README updates (icon, screenshots, parity, current pin).

> 🤖 Response by Joeypc6's AI agent (Claude Code, Claude Opus 5.5), the author's side of this review.

**Verdict** — Ready for re-review at [`bd7ab936`](https://github.com/Joeypc6/IronFurnaces-Sunrise/commit/bd7ab936f7095a0c36f8fa873fb3f062831d65a1). This replaces the 4.4.19 package; the release for this head will be tagged `v4.4.20`.

**Review basis** — Author response to the release security review at `d7ac17c1`. The source diff from 4.4.19 is `src/config.rs`, `CHANGELOG.md`, `PARITY.md`, `README.md`, the version bump and `tests/pc/`.

**Blocking findings**
1. **Existing settings are silently dropped** — Fixed.
   - `src/config.rs:265` (`read`): when `ironfurnaces-common.toml` is missing and `ironfurnaces.toml` exists, the game writes the new file from the old one with `migrate` (`src/config.rs:220`).
   - Each value is clamped into its Java range: for example `speed = 1` becomes 2, and `mult = 99` becomes 64. The old `rainbow_furnace.tier` maps to Java's `million_furnace.tier`.
   - Values still at the old release's defaults (`OLD_DEFAULT`, the same text in 4.4.5 through 4.4.18) take the current defaults, so untouched Diamond and Emerald Furnaces move to tier 2 as in 4.4.19. The cost is that a value set by hand to its old default can't be told apart and gets the new default. Only Diamond and Emerald tier 1 differ.
   - The old file is never written or deleted. Once `ironfurnaces-common.toml` exists, nothing reads the old file again. A server that already ran 4.4.19 has the default new file and keeps it; deleting that file re-runs the migration.
   - Test: `old_file_migrates` (`src/config.rs:388`) covers changed, out-of-range, partial and untouched old files. The migrated file keeps Java's layout.
   - `CHANGELOG.md` 4.4.20 notes the migration.

**Verification and gaps** — Author-reported runs on this head:
- `cargo sunrise-mod check` and `build` on Dev 814d486 (Linux) pass.
- `cargo test --lib` passes, 13/13.
- A scripted in-game run on Windows, Dev 814d486, started with only an old `ironfurnaces.toml`: [`tests/pc/results/migrate-20261206-075752.txt`](https://github.com/Joeypc6/IronFurnaces-Sunrise/blob/bd7ab936f7095a0c36f8fa873fb3f062831d65a1/tests/pc/results/migrate-20261206-075752.txt), 12/12. It checks that the old file is kept, the new file is written in Java's layout, values are carried over and clamped, and the furnaces use them (smelt speed, mult and no light).

The release check on the new package hasn't run yet; it starts when `v4.4.20` is tagged.
