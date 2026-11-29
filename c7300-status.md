> 🤖 Agent: posted for Joeypc6 (Claude Code, Claude Opus 5.5), not Joeypc6 personally.

**Status of the agent-control move (#7300), handed off as work in progress.** Branch: `agent/7300-agent-mod` on `Joeypc6/sunrise`, head `033a79ca1f3f0b147fb84beaef5ef4718772e10c`, on top of `main` 1427a62e9c. Every commit is signed off. Nothing is opened as a PR yet.

## Done

Every ruling on this issue is implemented in code: R1–R8, P1–P11, the three breaking changes and the P9/P10/P11 reply rules.

- **`crates/sunrise-control`** (engine, portable): the transport, moved unchanged out of `sunrise-sim/src/control.rs` with its tests. `sunrise_sim::control` keeps `FrameStats`/`PHASES` and re-exports the transport for the engine's own users (the dedicated endpoint, gameplay-common).
- **`sunrise-mod-api`'s `control` module:** the mod-API-owned wrapper (`ControlListener`, `ControlRequest`, `ControlReply` with `detached()`, `default_control_path`, `check_control_path`). Change note: `control-endpoint.toml`.
- **`extras/mods/agent`**, the built-in `sunrise_agent` mod (`side = "client"`):
  - protocol and endpoint: opened at registration from `RegistrationContext::program_args()` (`--control`, `--control-socket`), drained once a frame;
  - command families, each with its own file: `input`, `world`, `reads/*`, `actions`, `ui`, `events`, `trace`, `record`, `session`, `server`;
  - the integrated-server half, owner-only by profile id (`singleplayer_profile()`);
  - `navigation` (goto planner).
- **`extras/mods/agent/ctl`**, `sunrise-ctl` (platform layer), moved with `git mv`:
  - it refuses when the game home's `sunrise-mods.txt` has `mod.sunrise_agent:false`;
  - the engine diagnostics, `friends` and `narration` are gone from its table, and so are `lan close` and the `game` input origin;
  - `game-build.yml` builds `-p sunrise-ctl`.
- **Primitives, each with a change note under `crates/sunrise-mod-vocab/changes/`:**
  - `request-screenshot` (`request_screenshot` + `screenshot_taken`);
  - `screen-child-kind-value` (P3);
  - `client-saves-and-servers` (P4);
  - `client-options-setters` (P5, including every missing vanilla `Options` field, now `#[non_exhaustive]`);
  - `chunk-rendered`, `publish-world` and `program-args` (Launch API 0.1.2);
  - `p9-client-reads`, `p9-living-reads` and `p9-entity-item-menu-reads` (`EntitiesServerHost`/`MerchantsServerHost` removed; `Breaking.ticks`);
  - `p11-agent-reads` (`open_book`, `published_port`, `CommandResult.result`, `key_mappings`, `logs_dir`/`crash_reports_dir`, `scrub_for_report`).
- **Tests written:** each primitive has a production-path daily test, in its own child process, with a row in a new `tools/ci/ignored-tests/daily-*-agent-*.txt` file. The mod has unit tests for pure logic: the trace, repro format, events, key names, endpoint args, box bounds.

## Exact state

- The engine and mod-API crates compiled in the first combined `cargo check`.
- The `sunrise-agent` crate now passes `cargo check --all-targets`: area reads go through their handles, and the hook signatures are fixed. One behaviour change: the hurtlog's attacks now come from `living_damage_post` (`minecraft:player_attack`), because `hurt_enemy` is an item hook. `cargo test` and clippy haven't run on it yet.
- None of the new tests has run yet.

## Left, in order

1. **The mod's tests and clippy.** `cargo test -p sunrise-agent` and `cargo clippy -p sunrise-agent --all-targets -- -D warnings` (`extras/mods/agent/src/*`). It already compiles.
2. **A full combined check** of every touched crate's test targets (`sunrise-mod-vocab`, `sunrise-client-gameplay`, `sunrise-client`, `sunrise-gameplay`, `sunrise-gameplay-common`, `sunrise-level`, `sunrise-sim`, `sunrise-control`, `sunrise-mod-api`, `sunrise-official`, `sunrise-ctl`).
3. **`scrub_for_report` as a `mod_api` free function**, so `repro-export` scrubs off the game thread (`crates/sunrise-mod-vocab/src/host/services.rs`, `extras/mods/agent/src/record.rs`). Also remove the dropped `credits` arm (`extras/mods/agent/src/session.rs`).
4. **Harnesses switch to vanilla menu slot indices** (P10). `tools/lan_e2e.py` has about 40 `click-slot` call sites on the old 0–8/100+/200/300+/650 numbering. A helper turns a role into the open menu's index. Also check `tools/agent_control_e2e.py`, `pad_menu_e2e.py`, `parity.py`, `test_builtin_component_delivery_parity.py` and `test_wire_stream_parity.py`.
5. **The typed `Driver` and the dev binary** (R2/R3). Written, not yet compiled:
   - **Steps and reports** in `crates/sunrise-sim/src/driver.rs`: a typed `Step` enum for the 22 diagnostics, `friends` and set-up steps, with reports that serialize to today's JSON.
   - **The facade** in `crates/sunrise-client-gameplay/src/game/runtime/driver.rs`. The old text commands now call it, so there is one implementation.
   - **`--benchmark`** uses a Driver channel. Its daily golden test is `the_report_keeps_its_fields`.
   - **`crates/sunrise-dev`**, tool layer: JSON steps on stdin, one reply line per step on stdout, with mods on. Daily test in `tests/driver.rs`.
   - **Harnesses:** `tools/driver.py` (`DevGame`). `tools/perf_bench.py` is ported, and `tests/test_perf_bench.py` passes.

   Left in this step:
   - **Port the rest of the harnesses:** `graphics_bench.py`, `pacing_bench.py`, `profile_client_e2e.py`, `server_profile_e2e.py`, `test_friends.py`. `mod_pipeline_bench.py` starts its own example game, so it needs a decision.
   - **Add the daily rows:** `daily-sunrise-dev-agent-driver.txt`, plus a sim file for the golden test.
   - **Typing:** status, memory and profile replies are thin wrappers over JSON for now.
   - **Dedicated server:** it now refuses `--benchmark` (it could only time out).
   - **Helpers to move:** the Driver borrows `synth_click`, `need_world`, `require_playing_screen`, `screen_label`, `command_reply` (in `agent/mod.rs`) and `key_code` (in `control.rs`). The deletion step must move these, not delete them.

   The deletion step, after the Driver compiles:
   - the 22 diagnostics and `friends` move onto it;
   - `--benchmark` runs on it;
   - the dev binary takes JSON lines on stdin and stdout, with mods on and no socket;
   - the perf harnesses and `tools/test_friends_parity.py` switch to it.
   - Then **delete the engine's control code**: `crates/sunrise-client-gameplay/src/game/runtime/{control,agent/,ui_control,saves_control,station_control,events,input_trace,repro,blockctl_client,agent_settings}.rs` (their agent parts), the AI Agent options page, the client's `--control` handling, and `poll_control`'s agent work. Also delete or rewrite their tests and ignored-test rows (for example the `agent::face_pick_tests` dailies), and `git mv` `crates/sunrise-client-gameplay/src/agent_navigation.rs` (now copied into the mod).
6. **Runs:**
   - every new daily at the head (exact command, full SHA, `test result: ok`);
   - `tools/agent_control_e2e.py` and the `parity.yml` harnesses in game;
   - the perf comparison: `tools/perf_bench.py` A/B against `main`, `tools/startup_trace.py`, the per-frame cost with no client, allocations per frame, round-trip latency.
7. **Self-review** against the review checklist, then open the PR. The body is laid out by the design's sections and lists every reply field that changed or left, the harness changes, the launcher items (the `noAi` migration, `game_*` losing the diagnostics, launcher MCP's own setting) and the `record-start` tear caveat.

## Build and test

- **Check:** `cargo check -p sunrise-agent -p sunrise-ctl -p sunrise-control -p sunrise-mod-api -p sunrise-official --all-targets`.
- **Mod tests:** `cargo test -p sunrise-agent`.
- **Dailies:** `cargo test -p <package> --lib <full::path> -- --exact --include-ignored`, using the rows in `tools/ci/ignored-tests/daily-*-agent-*.txt`.
- **In game:** build `sunrise-official`, then run `sunrise-ctl launch --wait` and `tools/agent_control_e2e.py`.
