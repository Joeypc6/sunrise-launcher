> 🤖 Agent: posted for Joeypc6 (Claude Code, Claude Opus 5.5), not Joeypc6 personally.

The full `python3 tools/pr_ready.py --quick` block for this head, on Windows 11 with no other flags, as promised in the body:

**pr_ready** (`tools/pr_ready.py --quick`, commit `20a5f8e1a060a058356560b2bc8b1f7a201750c9` dirty, against origin/main at 4fb4d9f56, 66 min 47 s)

| Check | Result |
| --- | --- |
| Scope | ✅ 16 files, +311 −13 |
| Test scope | sunrise-gameplay (touched), sunrise-gameplay-common (touched), sunrise-mod-api (touched), sunrise-mod-vocab (touched), sunrise-client (depends on sunrise-gameplay, sunrise-gameplay-common, sunrise-mod-api, sunrise-mod-vocab), sunrise-client-gameplay (depends on sunrise-gameplay-common, sunrise-mod-api, sunrise-mod-vocab), sunrise-client-lib (depends on sunrise-mod-api, sunrise-mod-vocab), sunrise-client-render (depends on sunrise-mod-api, sunrise-mod-vocab), sunrise-command (depends on sunrise-mod-vocab), sunrise-entity-data (depends on sunrise-mod-vocab), sunrise-game-data (depends on sunrise-mod-vocab), sunrise-hot-paths-game (depends on sunrise-mod-api), sunrise-items (depends on sunrise-mod-vocab), sunrise-level (depends on sunrise-mod-api, sunrise-mod-vocab), sunrise-mod-dimension-game (depends on sunrise-mod-api), sunrise-mod-host (depends on sunrise-mod-api), sunrise-mod-package (depends on sunrise-mod-vocab), sunrise-mod-pipeline (depends on sunrise-mod-vocab), sunrise-mod-render (depends on sunrise-mod-api), sunrise-modding-examples (depends on sunrise-mod-api), sunrise-native-build (depends on sunrise-mod-vocab), sunrise-parity-fixtures (depends on sunrise-gameplay, sunrise-gameplay-common), sunrise-port-pack (depends on sunrise-mod-api), sunrise-sim (depends on sunrise-mod-api, sunrise-mod-vocab), sunrise-world (depends on sunrise-mod-vocab), cargo-sunrise-mod (depends on sunrise-mod-package, sunrise-mod-pipeline, sunrise-native-build, sunrise-port-pack), sunrise-client-input (depends on sunrise-game-data), sunrise-game (depends on sunrise-client, sunrise-client-lib, sunrise-mod-host, sunrise-mod-package), sunrise-platform (depends on sunrise-world), sunrise-protocol (depends on sunrise-world), sunrise-server-profiles-http (depends on sunrise-level), sunrise-stage (depends on sunrise-mod-package), xtask (depends on sunrise-mod-package), sunrise-bots (depends on sunrise-protocol), sunrise-discord (depends on sunrise-platform), sunrise-friends (depends on sunrise-platform), sunrise-heartbeat (depends on sunrise-platform), sunrise-official (depends on sunrise-game, sunrise-platform), sunrise-perf-overlay (depends on sunrise-platform), sunrise-perf-share (depends on sunrise-platform), sunrise-reconnect (depends on sunrise-platform), sunrise-server (depends on sunrise-platform), sunrise-server-files (depends on sunrise-protocol), sunrise-server-launch (depends on sunrise-platform), sunrise-telemetry (depends on sunrise-platform), sunrise-perf (depends on sunrise-perf-share), sunrise-relay (depends on sunrise-friends) |
| Cargo.lock | ✅ unchanged |
| Public tree | ✅ (4 s) |
| Repository hygiene | ✅ (3 s) |
| Layers | ✅ (1 s) |
| Addresses | ✅ (13 s) |
| Launcher mirrors | ➖ launcher mirrors untouched |
| Port map | ✅ (6 s) |
| Export lists | ✅ |
| Test stand-ins | ✅ (1 s) |
| Gameplay layers | ✅ |
| Python tests | ❌ 2768 run, FAILED (failures=35, errors=27, skipped=106) (50 min 11 s) |
| rustfmt | ✅ (1 min 21 s) |
| clippy | ❌ failed (8 min 28 s) |
| holder actor | ✅ (2 min 18 s) |
| tests: cargo-sunrise-mod, sunrise-bots, sunrise-client, sunrise-client-gameplay, sunrise-client-input, sunrise-client-lib, sunrise-client-render, sunrise-command, sunrise-discord, sunrise-entity-data, sunrise-friends, sunrise-game and 35 more | ❌ 4646 passed, 2 failed (43 min 6 s) |
| doc tests | ✅ 142 passed (7 min 43 s) |
| Surface report | ➖ CI's verify reports it: the base tool build needs POSIX file locking |
| content root tests | ➖ content root untouched |
| tokens.css up to date | ➖ theme untouched |
| dispatch tests clippy | ✅ (1 min 46 s) |
| dispatch tests tests | ✅ 77 passed (1 min 58 s) |
| Parity | ➖ not run (--quick): CI's parity job picks the affected harnesses |
| Data-backed cargo tests | data-backed tests not run: content root untouched |
| Label | player-facing: `feature` if players get something new, no label for a fix (`release-now` if urgent) |

The ❌ rows, all from outside this PR:
- **clippy:** pr_ready uses the local Rust 1.100 here. Its new `needless_bool` lint fires on main's code (the entity-id check over projectiles, tridents and the resident dragon part), which this PR doesn't touch. The same clippy with Rust 1.99.1, CI's toolchain, is clean on every touched crate (body, step 3).
- **Python tests:** Windows line endings. For example, `test_state_transcript_compare` reads `'26.3'` from a file written in text mode. None of the failing tests cover files this PR changes.
- **tests (2 failed of 4648):** `sunrise-client-render`'s `glsl_spirv_dump_matches_the_committed_fixture` and `light_reads_follow_vanilla_storage`, known Windows-only failures in unchanged code.
- `dirty` is one untracked local scratch file in the check folder, not part of the commit.
