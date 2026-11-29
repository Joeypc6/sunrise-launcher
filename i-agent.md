> 🤖 Filed by Joeypc6's AI agent (Claude Code), not by Joeypc6.

Design only. No code until the rulings in [§10](#10-rulings-needed) are made. Follows Ari's terms on #7278, which Joeypc6 agreed. Part of #6617. Builds on #7126 (`extras/mods/controllers`, `BuiltInMod`, client input injection). #7278 (mod-declared tools) is [§5](#5-mod-declared-tools-7278).

Read on main `ce865f93628bbe58beed250d48399c33dce68f13` and #7126 head `b52fc4c6bc169d8d32c51781dc54db8538384e26`. Paths are relative to the repo root. `CG` stands for `crates/sunrise-client-gameplay/src/game/runtime`.

## 0. What exists today

| Piece | Where | Size |
|---|---|---|
| Transport: Unix socket, or localhost TCP plus a token; one reader thread per client; 16 MiB lines | `crates/sunrise-sim/src/control.rs` (`Server`, `serve`, `connect`) | 1,089 lines |
| Command dispatch, drained on the game thread every loop turn | `CG/control.rs` (`poll_control:261`, `control_command_inner:488`) | 2,080 |
| Agent actions (goto, break, place, look-at...) as frame tasks | `CG/agent/mod.rs` | 2,672 |
| UI tree, saves, stations, LAN, events and waits, input trace, repro recordings, screenshot sequences | `CG/{ui_control,saves_control,station_control,events,input_trace,repro,screenshot_sequence}.rs` | about 3,800 |
| Agent Control setting, socket open and close, No AI gate | `CG/agent_settings.rs`, `crates/sunrise-core/src/no_ai.rs` | 264 + |
| `sunrise-ctl` CLI, its command table and `sunrise-ctl mcp` | `crates/sunrise-client/src/bin/sunrise-ctl/{main,commands,launch,mcp}.rs` (a bin of `sunrise-client-lib`) | 2,800 |
| MCP framing for `sunrise-ctl mcp` and `sunrise-server mcp` | `crates/sunrise-mcp` | 596 |
| Requests the client forwards to the integrated server | `ControlRequest` in `crates/sunrise-gameplay-common/src/game/world/owner_link.rs:72`, handled at `crates/sunrise-gameplay/src/game/world/owner_link_server.rs:93-191` | |

The socket answers **124** top-level commands. Checked against the typed mod API:

| Class | Count | Meaning |
|---|---|---|
| T | 64 | the typed API can do it today. About 16 of these need a server half (§3.3) or a vanilla `/command`: `tp`, `give`, `time`, `summon`, `fill`, `setblock`, `save`, `save-all`, `xp`, `effect`, `enchant`, `potion`, `container`, `simulation`, `mobs`, `hurtlog` |
| P | 19 | possible once #7126's `inject_*`, `screen_focus`, `screen_targets` and `ScreenWidgets::children/press` land |
| N | 19 | needs a new typed primitive (§10, R4) |
| E | 22 | engine diagnostics and test fixtures that read renderer or frame internals: `status` (renderer, streaming and audio census), `memory`, `stats`, `bench`, `fly`, `profile`, `trace`, `gpu-passes`, `section-*`, `gpu-culling`, `parallel-tick`, `screenshot-sequence`, `render-capture`, `server-hold`, `stall`, `sculk`, `dragon-hurt`, `trade`, `mount-menu` |

Two facts shape the design:

1. **`--benchmark` uses the same command queue, in-process and with mods off.** `CG/loading_window.rs:386-395` skips `start_mods()` ("Benchmarks measure the game alone"). It then drives `status`, `open`, `time`, `tp`, `look`, `fly`, `bench`, `gpu-passes`, `profile`, `section-*`, `gpu-culling` and `quit` through `Server::local()` (`crates/sunrise-sim/src/benchmark.rs`). The perf harnesses (`tools/perf_bench.py`, `graphics_bench.py`, `pacing_bench.py`, `mod_pipeline_bench.py`, `stress_scenes.py`) use the same E commands over the socket.
2. **Sunrise's own CI drives the game through this socket.** `parity.yml` runs `tools/test_*_parity.py`, which uses `connect`, `open`, `save-all`, `tp`, `fill`, `summon`, `give`, `setblock`, `container`, `click-slot`, `effect`, `xp`, `lan`, `friends` and `status`. `game-build.yml` builds and ships `sunrise-ctl` next to the game. The launcher's `game_*` tools run the installed version's `sunrise-ctl mcp`.

## 1. Mod layout

```
extras/mods/agent/
  sunrise-mod.toml        id = "sunrise_agent", builtin = true, side = "both" (§3.3), default on
  Cargo.toml              crate sunrise-agent: mod-api, sunrise-mcp, serde_json, log
  src/
    lib.rs                MOD_ID, MANIFEST_TOML, Hooks, the public tool events (§5) and emit() (§8)
    transport.rs          from crates/sunrise-sim/src/control.rs: endpoint, auth, threads, Stream
    protocol.rs           PROTOCOL, hello, help, line splitting, the reply envelope
    commands/             one module per family: input, look, world, inventory, screens, chat,
                          saves, lan, options, meta, diagnostics (§3)
    agent/                CG/agent/mod.rs plus sunrise_client_gameplay::agent_navigation (goto planner)
    events.rs waits.rs    CG/events.rs and events_common.rs (§7)
    trace.rs record.rs    input provenance, repro recordings and test scripts (§6)
    capture.rs            log and event capture (§8)
    tools.rs              mod-declared tools (§5)
    settings_ui.rs        the AI Agent page as a ModScreen, as #7126's settings_ui.rs
    server.rs             the integrated-server half (§3.3)
  ctl/                    crate sunrise-ctl: the CLI and `sunrise-ctl mcp`, moved from sunrise-client-lib
  assets/sunrise_agent/lang/*.json
```

- It is listed under Sunrise Extras in the launcher and is on in every build, not only Dev. Discovery and `BuiltInMod { manifest_toml, hooks }` work as in #7126 (`crates/sunrise-official/build.rs`, `crates/sunrise-mod-host/src/builtins.rs`).
- `sunrise-ctl` stays a separate binary with the same name, flags and exit statuses. It ships in the same place (`game-build.yml`, `xtask` packaging), so the launcher's `game_*` passthrough keeps working without a launcher release.
- The `sunrise-ctl` crate does not link the game. It needs only the transport client (`connect`, `Stream`), which `sunrise-agent` exports from `transport.rs`, plus `sunrise-mcp`.
- `sunrise-mcp` stays in `crates/`: `sunrise-server mcp` uses it too, and the server's tools are out of scope (§3.4). It is protocol framing with no game access.

## 2. What moves, and what stays

**Moves into `extras/mods/agent` in the same PR, and is deleted from the engine:**

- the transport (`crates/sunrise-sim/src/control.rs`: `Server::start`, `serve`, auth and endpoint files), `default_path` and `check_path`;
- `CG/control.rs` command dispatch, `CG/agent/`, `ui_control`, `saves_control`, `station_control`, the agent parts of `events` and `input_trace`, `repro`, `blockctl_client`, `agent_settings`, the AI Agent options page and the `agentControl` extras key;
- `crates/sunrise-client/src/bin/sunrise-ctl/`;
- `docs/agent-control.md` and `docs/sunrise-ctl-commands.md`, which move into the mod folder. `the_generated_reference_is_up_to_date` moves with the table;
- the agent rows of `ControlRequest` and their handlers. Their work moves to the mod's server half (§3.3).

**Stays in the engine:**

- **The benchmark driver.** It becomes a typed in-process API, `sunrise_client::benchmark::Driver`, with no socket and no text lines. The benchmark calls `Driver::open_world`, `fly`, `bench` and so on directly, so `--benchmark` still runs with mods off. Today's string queue (`Server::local`) is deleted.
- **Engine diagnostics** (the E commands). They are reachable from the mod only through the typed `ClientDiagnostics` interface in R2. Their implementations stay where they are, so frame stats, pass timing, section switches and fixtures are not duplicated (checklist A8).
- **Neutral pieces #7126 keeps:** `MenuFocus`, input injection, screen reads.
- **The dedicated server's own endpoint** (`crates/sunrise-gameplay/src/game/interface/dedicated/status.rs:60`, `server-status`, `console`, `rcon`...). It is not the agent surface and stays until the server-tools PR.

**The No AI switch.** Switching `sunrise_agent` off replaces it.
- In the game: the mod is off, so no socket opens and no agent code runs. A refusal check is not needed.
- `sunrise-ctl` refuses (exit 4, the same `REFUSAL` text) when the home's `sunrise-mods.txt` says `mod.sunrise_agent:false`.
- Migration on first start: `noAi:true` in `sunrise-extras.txt` becomes `mod.sunrise_agent:false`, and the key is dropped.
- `sunrise_core::no_ai` keeps `is_on(home)` as a read of the mod switch for the companion (#1068) and the launcher. `set` writes the mod switch.
- **Launcher side (noted here, not built here):** Settings > AI's No AI toggle becomes the `sunrise_agent` row under Sunrise Extras. `sunrise-launcher mcp` gets its own launcher setting, independent of the game mod.

## 3. The private protocol

### 3.1 Wire

The wire is unchanged: one text line in, one JSON line out, Unix socket or localhost TCP with `auth TOKEN`, `PROTOCOL = "0.1.0"`, and the same `hello` features.
- Only `sunrise_agent` and its `sunrise-ctl` speak it. The engine has no control-line hook, so there is no general "control lines for mods" seam (Ari's term).
- Mods reach agents only through the typed tool events (§5).

### 3.2 Threads and timing

- **Opening.** The mod opens the endpoint in `client_setup`, or in `register` when the game was started with `--control` (R5). Its listener and per-client threads are today's code.
- **Draining.** Requests go over an mpsc channel and are drained in `render_frame_pre` (once a frame, in a world or not, `crates/sunrise-mod-vocab/src/hooks/render_frame_pre.rs:4`). That is where `poll_control` runs today (`window_handler.rs:403`). Frame tasks (`goto`, `break`, `wait`, waits) advance in `client_tick_post`.
- **Before the first frame** (resource loading), the listener thread answers `hello` and `status` → `{"loading": true}` by itself, and holds the other lines until the first frame. Today `wait-ready` relies on this.
- **With no client connected**, no wait pending and no recording running, the per-frame work is one relaxed atomic load and a return. Today `poll_control` always does `widgets::end_frame`, narration, `poll_repro`, `poll_profile` and `advance_agent`. The engine keeps `end_frame` and narration because they are not agent work.

### 3.3 The integrated-server half

`side = "both"`. The server half registers one custom payload, `sunrise_agent:req`, and answers it only for the integrated server's owner, never on a dedicated server (R6). It handles:

- `give` (`player_give_stack`), `summon` (`level_spawn_mob`), `setblock`/`fill`/`getblock`/`container` (`level_set_block`, `level_edit_blocks`), `time` (`level_set_clock_time`), `xp`, `effect` (`living_add_effect`), `save`;
- `command` with output (`run_command_with_output`);
- `mobs` (`mob_goals`), `hurtlog` (`living_damage_post`, `hurt_enemy` listeners, recorded only while an agent is connected), `simulation` (entity visits).

These all exist on `ServerHost` today. Cheats are bypassed exactly as today's owner requests bypass them, and only for the owner. On a remote server, `setblock`/`fill` still go out as `/setblock`, and the other commands keep today's "requires a single-player world" error.

### 3.4 Server tools

Server tools come in a later PR (Ari). It would put `sunrise_agent`'s server half behind the dedicated endpoint.

## 4. The command families after the move

| Family | Implemented with |
|---|---|
| input (`key`, `release`, `mouse`, `type`, `click-at`, `drag-at`, `scroll-at`, `mouse-move`) | `vanilla_key_mapping_set_down/click` (`crates/sunrise-mod-vocab/src/host/client_input.rs:183,206`) for gameplay; #7126 `inject_*` for raw keys, chars, pointer and scroll |
| look and move, actions, `goto` | `set_local_rotation`, `camera`, `crosshair_target`, mappings, `select_hotbar_slot`, `open_inventory`; the planner moves as is |
| world and entity reads, `state`, `inventory`, `menu`, `effects` | level, entity, menu and effect reads |
| screens (`screen`, `ui`, `click`, `set`, `click-button`, `click-gui`, `book`, `close`, `resume`, `pause`, `respawn`, `click-slot`) | `screen_widgets` + #7126 `children`/`press`/`screen_targets`/`screen_focus`, `menu_click`, `close_screen`; the widget kind and value fields need R4.c |
| chat | `send_chat`, `client_chat_received`, `client_titles`; the mod keeps its own ring |
| `disconnect`, `quit`, `save` | `leave_server`, `request_client_quit`, the server half |
| diagnostics (the 22 E commands) | `ClientDiagnostics` (R2), same replies as today |
| N commands (`pad`, `screenshot`, `open`, `connect`, `worlds`..., `options-*`, `options PAGE`, `lan open/close`, `friends`, `narration`, `record-start` world copy, `record-replay`) | the primitives in R4 |

**Replies.** Every command keeps its name, arguments and reply fields, so `sunrise-ctl`'s table, its schemas and the launcher's `game_*` tools do not change.
- Where a reply came from engine state the API does not expose, the gap is in R4. A field is never silently dropped.
- `tools/agent_control_e2e.py` and the parity harnesses are the acceptance test: unchanged scripts, unchanged results.

## 5. Mod-declared tools (#7278)

This revises our second #7278 comment. Nothing new is needed in the engine.

`sunrise_agent` exports two client events from its root crate (`docs/modding/src/concepts/mod-events.md`):

```rust
#[derive(mod_api::Event)]
#[event(id = "sunrise_agent:list_tools", side = client)]
#[non_exhaustive]
pub struct ListAgentTools { tools: Vec<ToolSpec> }   // add(ToolSpec::new(MOD_ID, "scan", description, SCHEMA))

#[derive(mod_api::Event)]
#[event(id = "sunrise_agent:call_tool", side = client)]
#[non_exhaustive]
pub struct CallAgentTool { name: ToolName, args: serde_json::Value, answer: Option<Result<serde_json::Value, ToolError>> }
```

- **Declaring.** A mod declares `sunrise_agent = { version = "^0.1", optional = true }` and adds `#[subscribe]` methods under `#[cfg(feature = "sunrise_agent")]`. The handler gets `&mut dyn ClientHost` on the game thread.
- **Names.** A tool's name is `<modid>.<tool>` on the wire. MCP allows `[A-Za-z0-9_.-]`, mod ids are `[a-z0-9_]{1,64}` (`valid_mod_id`, `crates/sunrise-mod-package/src/manifest.rs:565`), and no built-in tool name has a dot.
  - `ToolSpec::new` takes the listener's mod id. `ListAgentTools::add` refuses a spec whose id is not the listening mod's.
  - The tool part is `[a-z0-9_]{1,64}`, the same rule as mod ids (no new limit, checklist A6).
- **Schema.** The schema is a `&'static str` of JSON, parsed once at the first list. It is refused unless it is an object schema, the same check `sunrise-ctl`'s own test applies to built-ins (`tools_have_schemas_and_unique_names`, `mcp.rs:272`).
- **Private lines.** The protocol gains two lines: `mod-tools`, which posts `ListAgentTools` and caches the result until the mod set changes, and `mod-tool NAME JSON`, which posts `CallAgentTool`.
  - `hello` adds the feature `mod-tools`.
  - `sunrise-ctl mcp` appends the list to `tools/list`, and `call_tool` forwards dotted names.
  - The launcher's `game_*` passthrough lists `game_<modid>.<tool>` with no change, because it relists `sunrise-ctl`'s tools (launcher side: honour `ttlMs`, `sunrise-mcp` `LIST_TTL_MS`).
- **Errors.** No answer, an `Err`, a disabled mod, or a listener that panicked all become `isError: true`. Event dispatch already skips switched-off mods and switches off a panicking listener for the session (`crates/sunrise-mod-vocab/src/mod_events.rs`).
- **Cost.** Nothing runs per tick or frame. A post with no listeners is one table lookup. With `sunrise_agent` off, nothing runs.
- **Scope.** This covers client tools only. Synchronous handlers come first. A handler that needs frames returns `Pending`, finishes later through `sunrise_agent::finish_tool(id, result)`, and is bounded by `sunrise-ctl --timeout`.

## 6. Record and replay as tests

**Today.**
- Repro recordings (`CG/repro.rs`: `inputs.jsonl`, `state.jsonl`, `events.jsonl`, `world/`) replay raw window events "best effort".
- `script` runs a command file.

**New in the mod** (no engine change beyond R4.e):

- **Recording.** `record-start --test NAME` records the agent lines the session sent, not raw window events. It also records the waits that ended each action, with tick stamps. It writes `NAME.sunrise-test` (JSON lines) next to a copy of the world.
- **The test file.** It is a list of steps: `{"do": "<command line>"}`, `{"wait": <wait-for condition>}` and `{"expect": {"cmd": "state", "path": "/player/health", "eq": 20}}`.
  - Expectations compare exact JSON values, or `exists`/`absent`. There are no tolerances.
  - `expect` lines are written by hand, or are added by `record-stop --expect` from the final `state` for the paths the author names.
- **The runner.** `sunrise-ctl test FILE... [--offscreen] [--junit OUT]` copies the recorded world, starts the game paced (`--paced` already stops a single-player world between calls), runs the steps, and reports pass/fail per step with the first mismatch.
  - It exits 0 only when every step passes. That makes in-game mod tests a CI step: `cargo sunrise-mod test --ingame` can call it later (SDK side, a separate PR).
- **Replay of user input** (`record-replay`) stays best effort and is not a test.

## 7. Wait-for conditions

**Today:** `screen NAME`, `widget ID`, `loaded`, `chat TEXT` and `event KIND`.

**Added, client view:**

| Condition | Holds when | Source |
|---|---|---|
| `chunk X Z [loaded\|rendered]` | the client has the chunk (and it is meshed) | level reads; `rendered` needs R4.g |
| `entity TYPE [near X Y Z R] [count N]` | at least N entities of the type are in range | `level_visit_entities_in` |
| `block X Y Z STATE` | the block state equals STATE | `level_block_state` |
| `log REGEX [--mod ID] [--level L]` | a captured log line matches | §8 |
| `mod-event ID` | a mod's `emit` (§8) fired | §8 |
| `ticks N` | N client ticks have passed | `client_tick_post` |
| `all [...]`, `any [...]` | composition | |

- Waits are checked in `client_tick_post`, and only while one is pending. The default timeout (30 s) and the maximum (3600 s) stay as today.
- A regex is compiled once when its wait is created, never per tick (checklist A9).

## 8. Log and event capture

- **Logs.**
  - `capture start [--logs] [--mod ID] [--level L]` and `capture read [--since SEQ]` serve the game's log lines for an agent, with sequence numbers.
  - First version: the mod reads the game's log file from the offset where the capture started, on its own thread, only while a capture runs. It filters by target (a mod's `log` target is its id).
  - No new primitive, no cost when off.
  - A typed log tap would avoid the file read (R4.h). It is optional.
- **Events.**
  - `events` and its 256-entry ring move unchanged.
  - `sunrise_agent::emit(host, kind, json)` lets any mod put its own events into the stream, for `wait-for mod-event` and test expectations. It is a plain function exported from the agent mod, guarded by `if_installed!`, and costs one atomic load when no agent is connected.
- **Hurt and damage.** `hurtlog` moves to the server half (§3.3).

## 9. Performance plan (numbers go in the PR)

- **Setup.** Measured like-for-like on one machine: release build, offscreen, same seed and route, 5 runs each, median and p99. The runs are main at the merge base against the branch, and on the branch, the mod on with no client, the mod on with a client polling `state` at 10 Hz, and the mod off.
- **Bar.** Every number is equal to or better than main within run-to-run noise, which is stated in the table.
- **Per-frame cost.** The per-frame cost with no client is shown to be one atomic load (the `render_frame_pre` listener body), plus the flat dispatch to one listener.

| Metric | How |
|---|---|
| Frame time (mean, p99) | `sunrise-ctl bench 8` on the benchmark flight (`fly`), and `--benchmark` itself, which must not change because mods are off there |
| Client tick (MSPT) and hitches over 1 ms | `profile client start/stop` over the same route |
| Memory | RSS at the title screen and after 60 s in a world; allocations per frame (`alloc_count`) with no client and with a client |
| Startup | process start to the first title frame, and to `wait-ready` in a world |
| Control round trip | `hello` and `state` × 1000, p50 and p99 |
| Binary size | `sunrise-official` and `sunrise-ctl` |

**Tests (to `tmp/PR-REVIEW-CHECKLIST.md`):**
- Transport, protocol and tool registration tests drive the real socket and the real event dispatch through the mod's public entry points. There are no test-only hooks in production code.
- The in-game tests are `tools/agent_control_e2e.py` (unchanged), a new `mod-tools` case (a fixture mod declares one tool and is called through `sunrise-ctl mcp`), a `test` runner case (a recorded test passes, then fails when one expected value is changed), and the new wait conditions.
- Any daily test runs in its own child process, with a row in a new sorted `tools/ci/ignored-tests/daily-sunrise-agent-*.txt` file and a passing run at the head.

## 10. Rulings needed

Each one is a new engine or mod-API primitive or a policy. Our recommendation is first.

- **R1. Phasing.**
  - Moving 124 commands, the CLI, recordings and a settings page is a very large PR. We propose three PRs:
    1. the N primitives (R4), each with its own change note, which can be several small PRs;
    2. the move itself: mod, transport, CLI, MCP, T/P/E commands, the No AI switch, perf numbers;
    3. the extras: #7278 tools, test runner, new waits, capture.
  - Alternative: one PR for everything after #7126, as Ari's terms say. Which do you want?
- **R2. Engine diagnostics as a typed interface** for the 22 E commands. We recommend `ClientHost::diagnostics() -> Option<&mut dyn ClientDiagnostics>`. It returns `Some` only to a mod whose manifest says `builtin = true`, and takes typed arguments: `bench(window) -> BenchReport`, `fly(path) -> FlightReport`, `frame_stats() -> FrameStats`, `set_gpu_pass_timing(bool)`, `render_switch(RenderSwitch, bool)`, `stall(Duration)`, `hold_server(bool)`, `fixture(Fixture)`, and the `status` census.
  - Alternatives: (b) the E commands leave the agent surface, and the perf harnesses use the `Driver` through a dev-only binary. (c) They stay as a string channel, which is rejected as the string seam Ari ruled out.
- **R3. The benchmark driver** becomes a typed in-process `Driver`, and `Server::local` and the string queue go. OK?
- **R4. New typed primitives** (client side; each gets a change note):
  - (a) `inject_pad(PadInput)`, a virtual gamepad for `pad`. Alternatively, `pad` moves to `sunrise_controllers` as a tool through §5, which needs no primitive. That is our pick.
  - (b) `request_screenshot(path) -> Ticket`, for `screenshot`. The `screenshot` hook is F2-only.
  - (c) `ScreenChild` gains `kind`, `value` and `selected`, for `ui`/`set` on Sunrise's own screens. Please confirm whether `screen_widgets()` sees the title, options and world-list screens.
  - (d) `saved_worlds()`, `open_world(folder, seed, mode)`, `rename_world`, `backup_world`, `delete_world`, `saved_servers()`, `join_server(addr)`, for `worlds`, `open`, `connect` and friends.
  - (e) `world_snapshot(dest)` on `ServerHost` (save, then copy while held, as `SaveThenWait` does), for test recordings.
  - (f) `option(key)` / `set_option(key, value)` over every `options.txt` key, plus `open_screen(VanillaScreen)`.
  - (g) `chunk_rendered(x, z)` for `wait-for chunk rendered`.
  - (h) Optional: a `log_record` listen hook (level, target, message), so capture needs no file read.
  - (i) `publish_world(settings)` and `narration_recent()`.
  - (j) Friends host, stop and status: `friends` is Sunrise-layer code (`sunrise-friends`), so we propose the friends crate exposes its own typed call to the agent mod rather than a mod-API primitive.
- **R5. Opening the socket from `register`** when started with `--control`, before `client_setup`, so `hello` and `wait-ready` answer during loading. Is a built-in allowed to start threads in `register`?
- **R6. The owner-only server half.** The cheat-bypassing requests (§3.3) need the server half to know that the payload came from the integrated server's owner. Is there a `ServerHost` read for "this player owns this integrated server", or is one needed?
- **R7. Input provenance.** `input-log` tags events `user`, `agent` or `game`. The mod can tag its own injections and see the user's through input hooks. But #7126's injection bypasses device-input hooks, so another mod's injection would look like nothing. Should `inject_*` carry an origin the hooks can read, or is an "agent and user only" trace enough?
- **R8. Engine-only builds.** A bare engine build (`docs/layers.md`: "complete vanilla-like game") has no control socket. Should the parity harnesses (`parity.yml`) build `sunrise-official`, which is fine for CI? Or must the engine build keep a test-only socket?
