> 🤖 Agent: posted for Joeypc6 (Claude Code, Claude Opus 5.5), not Joeypc6 personally.

**Ruling requests for the move PR's primitives.** These are the exact shapes; nothing here is written yet. Each one gets its own change note under `crates/sunrise-mod-vocab/changes/`, and all of them are client-side unless marked. Read on main `ce865f93628bbe58beed250d48399c33dce68f13`.

**P1. Transport crate (structure, not mod API).**
- New crate `crates/sunrise-control`, at layer **platform**, holding `Server`, `serve`, `connect`, `Stream`, `default_path`, `check_path` and the token auth. It moves out of `crates/sunrise-sim/src/control.rs` unchanged, with its 16 tests. Its dependencies are std and `serde_json`.
- `sunrise-sim` keeps `FrameStats` and `PHASES`; they are frame stats, not transport.
- The engine users (`sunrise-gameplay/src/game/runtime/loading_server.rs`, the `pub control` in `sunrise-gameplay-common/src/game.rs`, `dedicated/status.rs`) and the mod's transport all depend on it.
- Why platform: `sunrise-sim` is `engine` in `tools/layers.json`, and the Sunrise layer may not depend on the engine.

**P2. `request_screenshot(&mut self, path: ScreenshotPath) -> Result<ScreenshotTicket, ScreenshotError>`.**
- Anchor: `Screenshot.grab`, which reads back at the end of the frame.
- `ScreenshotPath` is an absolute file path, refused if it is a symlink. This matches the existing `screenshot` hook's path checks.
- The result arrives through `screenshot_taken(ticket, Result<[u32; 2], ScreenshotError>)`, a new listen hook fired after the PNG is written. The `screenshot` hook stays F2-only, so it still does not fire for these captures, as its doc says.
- The request is refused with `Unavailable` when called from inside the result hook (A7). One capture is pending at a time, and a second request returns `Busy`. That is what today's `pending` slot does, so it adds no new limit.
- Headless has no frame, so it returns `Unavailable`.

**P3. `ScreenChild` gains `kind: WidgetKind`, `value: Option<WidgetValue>` and `selected: bool`.**
- `WidgetKind` is `#[non_exhaustive]`: `Button`, `Checkbox`, `Cycle`, `Slider`, `EditBox`, `Tab`, `List`, `Other`.
- `WidgetValue` is `Text(String)` (`EditBox.value`), `Number(f64)` (`AbstractSliderButton.value`, 0..1), `Choice(Text)` (`CycleButton.value`'s message) or `Checked(bool)`.
- `selected` is `ContainerEventHandler.getFocused() == child`.
- Coverage, checked in the code: `screen_widgets()` (`crates/sunrise-client-gameplay/src/game/interface/screen_widgets.rs:1150`) discovers every screen `discover_screen_widgets` (`:1295`) draws:
  - the overlays (command, link, code of conduct, pack prompt, dialogs, book, sign editor) and the win screen;
  - options and debug options over the title;
  - the title family (title, world list, create world, multiplayer, through `title.draw_with_items`) and the remote loading overlay;
  - every in-world `Screen` (pause, death, stats, advancements, world options, friends, social, server links, command block, ...).
- It returns `None` without a framebuffer (`observed_screen_view` → `renderer_framebuffer()?`), so in headless today's `ui` has no typed equivalent. We propose `ui` answers "needs a window" there, as `screenshot` already does in headless.

**P4. Saves and servers.**
- `saved_worlds() -> Vec<SavedWorld>` (folder, name, last played, mode, hardcore, cheats, version): `WorldSelectionList` / `LevelStorageSource.loadLevelSummaries`.
- `world_folder(folder) -> Option<PathBuf>`.
- `rename_world(folder, name)`, `backup_world(folder) -> PathBuf` and `delete_world(folder)`: `EditWorldScreen` (`makeBackupAndShowToast`, `LevelStorageAccess.deleteLevel`). Refused while that world is open.
- `saved_servers() -> Vec<SavedServer>` (name, address): `ServerList.load`.
- Deferred requests: `request_open_world(folder | NewWorld { name, seed, mode }) -> bool` and `request_join_server(address) -> bool`. Both are recorded like `request_client_quit` and run after the hook returns, through the screens' own load path (`WorldOpenFlows`, `ConnectScreen.startConnecting`). They return `false` if a load is already pending.

**P5. Options, typed.**
- `set_input_options`, `set_graphics_options`, `set_gui_options`, `set_chat_options` and `set_audio_options`, each taking the struct its getter already returns (`crates/sunrise-mod-vocab/src/host/client_options.rs`). Each saves as `Options.save` does and applies the change as vanilla's option widget does.
- The structs gain the vanilla `Options` fields they don't have yet. The PR lists every added field with its `options.txt` key. Engine-only settings stay out, as in the Video+ ruling.
- Key binds: `set_key_mapping(name, key)`, anchor `Options.setKey`.
- `open_screen(VanillaScreen)`, where `VanillaScreen` is `#[non_exhaustive]`: the `OptionsScreen` sub-screens, `CreditsAndAttributionScreen`, `PackSelectionScreen`.

**P6. `chunk_rendered(x: i32, z: i32) -> bool`.**
- True when every non-empty section of the chunk has compiled geometry: the compiled-section state behind F3's rendered count.
- It is O(sections of one chunk), and the mod calls it only while a wait is pending. There is no per-frame cost.

**P7. `publish_world(settings: PublishSettings) -> Result<u16, PublishError>`.**
- `settings` holds the game mode, cheats and port (`None` picks one, as `HttpUtil.getAvailablePort` does). It returns the port.
- Anchor: `IntegratedServer.publishServer`.
- Refused on a remote server or when the world is already published. `lan close` is `unpublish_world()`; if vanilla has no matching method, we leave it out and keep only `lan open`. Please say which.

**R6, needs no primitive.** `ServerHost::singleplayer_profile()` (`crates/sunrise-mod-vocab/src/host/services.rs:310`, #4636) already returns the owner's UUID. The server half compares it with the sender's profile id, so the owner check is keyed on the id with existing reads. `PlayerRef::is_singleplayer_owner`, which matches on the name, is not used.

**R5, the endpoint path.** `client_setup` fires after the first client load, so after the loading window. The listener is therefore started in `register`. The mod then needs to know whether the game was started with `--control` / `--control-socket` and with which path, but no engine code may name the mod.
- **Recommended:** `RuntimeEnvironment::program_args() -> &[String]`, the arguments the engine's parser did not take: vanilla `Main`'s `nonOptions`, with NeoForge's program args as the precedent. The engine stops parsing `--control` on the client. The dedicated server keeps its `--control-socket`.
- **Alternative:** `RuntimeEnvironment::control_endpoint() -> Option<&Path>`, which is simpler but has no anchor.
- Either way, `sunrise-ctl launch` and the launcher's `play` keep passing the same arguments.

**(j) Friends: an open question.** Play with Friends lives inside the engine's client (`crates/sunrise-client-gameplay/src/game/network/friends.rs:345`, `client.friends`), so neither a library dependency nor a §5 tool exists for it yet. `tools/test_friends_parity.py` uses `friends host|stop|status`. We see three options:
1. `friends` moves onto the `Driver` with the E commands, and the harness uses the dev binary.
2. It stays on the agent surface through a typed `friends_*` primitive.
3. It waits for a Play with Friends built-in mod.

We recommend 1.

**Not primitives, but they ship in this PR.** The `Driver` facade, `sunrise-ctl` moving to `extras/mods/agent/ctl/`, and the No AI migration in the mod's `client_setup`.
