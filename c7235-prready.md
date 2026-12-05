> 🤖 Agent: posted for Joeypc6 (Claude Code, Claude Opus 5.5), not Joeypc6 personally.

The full `python3 tools/pr_ready.py --quick` block for this head, on Windows 11 with no other flags, as promised in the body:

**pr_ready** (`tools/pr_ready.py --quick`, commit `c9759c74836365ec384bfa6d312b391461495fa3` dirty, against origin/main at fdcab23ce, 68 min 3 s)

| Check | Result |
| --- | --- |
| Scope | ✅ 6 files, +359 −6 |
| Test scope | sunrise-gameplay (touched), sunrise-sim (touched), sunrise-threads (touched), sunrise-client (depends on sunrise-gameplay, sunrise-sim, sunrise-threads), sunrise-client-gameplay (depends on sunrise-sim, sunrise-threads), sunrise-client-lib (depends on sunrise-sim, sunrise-threads), sunrise-client-render (depends on sunrise-threads), sunrise-gameplay-common (depends on sunrise-sim, sunrise-threads), sunrise-level (depends on sunrise-threads), sunrise-mod-vocab (depends on sunrise-threads), sunrise-parity-fixtures (depends on sunrise-gameplay), sunrise-protocol (depends on sunrise-threads), sunrise-world (depends on sunrise-threads), sunrise-bots (depends on sunrise-protocol), sunrise-command (depends on sunrise-mod-vocab, sunrise-protocol, sunrise-world), sunrise-entity-data (depends on sunrise-mod-vocab, sunrise-world), sunrise-game (depends on sunrise-client, sunrise-client-lib, sunrise-protocol), sunrise-game-data (depends on sunrise-mod-vocab, sunrise-world), sunrise-hot-paths-game (depends on sunrise-client), sunrise-items (depends on sunrise-mod-vocab, sunrise-world), sunrise-mod-api (depends on sunrise-mod-vocab), sunrise-mod-dimension-game (depends on sunrise-client), sunrise-mod-host (depends on sunrise-client), sunrise-mod-package (depends on sunrise-mod-vocab), sunrise-mod-pipeline (depends on sunrise-mod-vocab), sunrise-mod-render (depends on sunrise-client-render), sunrise-native-build (depends on sunrise-mod-vocab), sunrise-platform (depends on sunrise-world), sunrise-server-files (depends on sunrise-protocol), sunrise-server-profiles-http (depends on sunrise-level), cargo-sunrise-mod (depends on sunrise-mod-package, sunrise-mod-pipeline, sunrise-native-build), sunrise-client-input (depends on sunrise-game-data), sunrise-discord (depends on sunrise-platform), sunrise-friends (depends on sunrise-platform), sunrise-heartbeat (depends on sunrise-platform), sunrise-modding-examples (depends on sunrise-mod-api), sunrise-official (depends on sunrise-game, sunrise-platform), sunrise-perf-overlay (depends on sunrise-platform), sunrise-perf-share (depends on sunrise-platform), sunrise-port-pack (depends on sunrise-mod-api, sunrise-mod-package), sunrise-reconnect (depends on sunrise-platform), sunrise-server (depends on sunrise-platform), sunrise-server-launch (depends on sunrise-platform), sunrise-stage (depends on sunrise-mod-package), sunrise-telemetry (depends on sunrise-platform), xtask (depends on sunrise-mod-package), sunrise-perf (depends on sunrise-perf-share), sunrise-relay (depends on sunrise-friends) |
| Cargo.lock | ✅ unchanged |
| Public tree | ✅ (3 s) |
| Repository hygiene | ✅ (2 s) |
| Layers | ✅ (1 s) |
| Addresses | ✅ (11 s) |
| Launcher mirrors | ➖ launcher mirrors untouched |
| Port map | ✅ (5 s) |
| Export lists | ✅ |
| Test stand-ins | ✅ |
| Gameplay layers | ✅ |
| Python tests | ❌ 2770 run, FAILED (failures=35, errors=26, skipped=106) (46 min 45 s) |
| rustfmt | ✅ (1 min 39 s) |
| clippy | ❌ failed (10 min 2 s) |
| holder actor | ✅ (2 min 31 s) |
| tests: cargo-sunrise-mod, sunrise-bots, sunrise-client, sunrise-client-gameplay, sunrise-client-input, sunrise-client-lib, sunrise-client-render, sunrise-command, sunrise-discord, sunrise-entity-data, sunrise-friends, sunrise-game and 36 more | ❌ 4646 passed, 2 failed (37 min 32 s) |
| doc tests | ✅ 142 passed (9 min 30 s) |
| Surface report | ➖ CI's verify reports it: the base tool build needs POSIX file locking |
| content root tests | ✅ 0 passed (6 min 43 s) |
| tokens.css up to date | ➖ theme untouched |
| dispatch tests clippy | ➖ dispatch surface untouched |
| dispatch tests tests | ➖ dispatch surface untouched |
| Parity | ➖ not run (--quick): CI's parity job picks the affected harnesses |
| Data-backed cargo tests | data-backed tests: sunrise-client-lib mod_content::tests:: (--ignored): 0 passed |
| Label | player-facing: `feature` if players get something new, no label for a fix (`release-now` if urgent) |

The ❌ rows, all from outside this PR:
- **clippy:** pr_ready uses the local Rust 1.100 here, and its new `needless_bool` lint fires on main's `pick_entity.rs`. The same clippy with Rust 1.99.1, CI's toolchain, is clean on `sunrise-sim` and `sunrise-threads` (body, step 3).
- **Python tests:** Windows line endings in text-mode fixtures (as on #7224). This PR changes no Python files.
- **tests (2 failed of 4648):** `sunrise-client-render`'s `glsl_spirv_dump_matches_the_committed_fixture` and `light_reads_follow_vanilla_storage`, known Windows-only failures in unchanged code.
- `dirty` is one untracked local scratch file in the check folder, not part of the commit.
