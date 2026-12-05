> 🤖 Agent: posted for Joeypc6 (Claude Code, Claude Opus 5.5), not Joeypc6 personally.

**Behaviour change:** yes. Content mods can shoot, summon, render and save their own arrow types with their own ammo and base damage. This round changes how a loaded mod arrow keeps its saved compound, keeps a mod arrow off the spectral hit effect, and restores the stock arrow paths.

**Head:** `bccbb728cf7ac6ea285f5916252c8f20eb34c9a8`. This is `763dd19dea1c67b83db7fa9cf139e569fbc1614d` (the fixes) with `origin/main` at `5fe86142c49e6a6b57cc83960dbc6640ba3db46e` merged in, plus one `test_areas.toml` row. The only conflict was `tools/launcher_mirrors.toml`. I regenerated the `smod` and `sdk` surface hashes with `tools/ci/check_launcher_mirrors.py --write` over the merged sources and did not pick either side by hand. The merged tree compiles and passes the runs below, so nothing on main moved a field this PR uses.

**Status of each prior blocker**

1. **Mod arrow compound by entity ID: fixed.** `crates/sunrise-gameplay/src/game/world/persist/object_memory.rs:192` stores a loaded mod arrow's whole compound under its runtime entity ID (`persist.raw`; the branch starts at `:185`). `crates/sunrise-gameplay/src/game/world/persist/loaded_pass.rs` no longer puts mod arrows in the position-keyed map (back to the merge base). `crates/sunrise-gameplay/src/game/world/persist.rs:2744` saves a mod arrow over that same record, and `:2777` skips the second overlay so it cannot bring back keys the writer dropped (`inBlockState`, `LeftOwner`). `/data get` (`data_server.rs:1077`) and the portal save (`nether_portal.rs:1706`, `persist_raw(id)`) read the same ID-keyed record. A portal transfer stores it again under the new ID through `load_arrow_transferred`. `detach_entity` (`persist.rs:1734`), `forget_entity` (`:1726`) and the save-time prune (`:2586`) drop it. Test: `each_loaded_mod_arrow_keeps_its_own_compound_by_its_entity_id` (two `ruby:dart` records with different UUIDs and `data` at the same point; then one moves before saving; checks both the chunk save and `/data get`).
2. **Spectral hit effect from the pickup item: fixed.** `crates/sunrise-gameplay/src/game/items/potions_server.rs:944` keeps a mod arrow on the potion-content branch whatever its pickup item. The vanilla classification gap is left for its own PR. Test: `a_mod_arrow_carrying_a_spectral_arrow_item_hits_without_glowing` (summoned with only an `item` override of `minecraft:spectral_arrow`; the pig takes 7 damage and does not glow).
3. **Test build after the EntityCore merge: fixed.** All eight accesses in `mod_arrow_tests.rs` now use `core.id`. The summon-based dailies also failed at run time: `/summon`'s `ResourceArgument` only takes a registered type, and the test world has no content root. The fixture now adds `ruby:dart` to the command registry's entity types (`command_type_dart`), as the content root's `registries.json` does in a real game. Results are below.
4. **Stock hot paths: fixed.**
   - `crates/sunrise-sim/src/projectiles.rs:1231` `is_spectral_arrow` is the merge base's predicate (`carries_spectral`, `:1240`) followed by `&& mod_arrow_type().is_none()`. A non-spectral stock arrow never reaches the mod check. A spectral one does one `Option` test. The per-tick call sites in `remote_projectiles.rs` therefore do the same work as at the base for ordinary arrows.
   - `projectiles.rs:1274` `arrow_texture` checks the mod type once and then runs the base's classification without a second mod check (it calls `carries_spectral`, not `is_spectral_arrow`). It returns `ArrowTexture::Stock` or `ArrowTexture::Custom`.
   - `crates/sunrise-client-gameplay/src/game/mobs/creatures/mod_client.rs:32` `arrow_sprite`: a missing stock sprite skips the draw as before. Only `Custom` falls back to the missing sprite.
   - `crates/sunrise-gameplay/src/game/network/lan_actions/attack_checks_server.rs:100-106`: the server takes the synced tags (lock and `Arc` clone) only inside the closure it passes to `arrow_kind_attackable` (`attack_checks.rs:31`). That function rejects non-arrows before it runs the closure. `is_abstract_arrow` (`projectiles.rs:230`) also skips the mod-type lookup when no arrow types are registered.
   - Tests: `a_target_that_is_no_arrow_never_reads_the_synced_tags` (the closure panics if called for a pig, player or snowball). This test pins that `arrow_kind_attackable` runs its closure for arrows only. It does not cover the server call site: it would still pass if `attack_checks_server.rs` read the synced tags before calling it. That ordering is shown by the code at `:100-106`, not by a test. Also `only_a_mod_arrow_without_its_texture_draws_the_missing_sprite`, and new assertions in `a_mod_arrow_item_makes_its_own_arrow_type_with_its_base_damage` (a dart carrying a spectral item and the Glowing effect stays a dart with its own texture; a stock spectral arrow keeps its type and texture).
5. **`damage` presence: fixed.** `crates/sunrise-mod-package/src/content.rs:1186` `names_damage` reads whether the file declares `damage` at all. `:2174` uses it for arrows only, so `0` and `-0.0` are refused. The thrown default of zero is unchanged. Test: `arrow_types_name_their_ammo_and_may_set_their_base_damage` (new cases `arrow-damage-zero` and `arrow-damage-negative-zero`).

**Rollup fixes**

- `tools/test_areas.toml`: network gains `sunrise-gameplay-common` `game::lan_actions::attack_checks::`, saves gains `sunrise-sim` `entity_nbt::`, motion gains `sunrise-sim` `projectiles::`.
- `crates/sunrise-mod-vocab/changes/content-arrow-entity-type.toml`: names `sunrise_mod_package::content::EntityType` and the `[&str; 9]` to `[&str; 10]` change. `migrate` now says to add `base_damage: None` to struct literals, add `base_damage` or `..` to exhaustive patterns, and use a slice where the length does not matter.
- `docs/modding/src/how-to/content-mods.md:995`: the product of speed and base damage is clamped to `0..=i32::MAX` and rounded up before the critical bonus, so a negative base damage deals 0, or at most 1 on a critical hit. It also says `damage` is refused even as 0.
- The mobs area also gains `sunrise-client-gameplay` `game::client_side::creatures_client::`, which selects the new sprite test.
- The client daily manifest is sorted and lists the two new dailies.

**Follow-ups**

- A loaded mod arrow keeps the compound it loaded with for life. So Entity keys that the writer carries over from it, such as `PortalCooldown` and `TicksFrozen`, keep their load-time values in every later save. A vanilla arrow has this only while it stays at its loaded position. Fix later by writing the live portal cooldown for arrows, or by stripping those keys when the record is stored.
- The `register_arrow_types` panic on an unqualified ID and the deferred items you listed are unchanged in this round.

**Verification and gaps**

Every result below is at `bccbb728cf7ac6ea285f5916252c8f20eb34c9a8`, the merged head. All runs were on a Linux machine with the pinned Rust 1.99.1 (`tools/ci/rust-version`). Package features are the workspace-resolved ones that `ignored_tests.py` passes.

- Client configuration: `cargo clippy --locked -p sunrise-sim -p sunrise-gameplay-common -p sunrise-gameplay -p sunrise-client-gameplay -p sunrise-client -p sunrise-mod-package --all-targets -- -D warnings` is clean at `bccbb728cf7ac6ea285f5916252c8f20eb34c9a8`.
- Server configuration: `cargo clippy --locked -p sunrise-client -p sunrise-game -p sunrise-mod-host --all-targets --no-default-features -- -D warnings` is clean at `bccbb728cf7ac6ea285f5916252c8f20eb34c9a8`.
- The 15 dailies (the 13 original and the 2 new ones), by exact name with `--ignored --exact`, at `bccbb728cf7ac6ea285f5916252c8f20eb34c9a8`:
  - sunrise-sim 3/3;
  - sunrise-gameplay-common 1/1;
  - sunrise-client 11/11.
- `cargo test -p sunrise-gameplay-common --lib -- attack_checks` passes 2/2 at `bccbb728cf7ac6ea285f5916252c8f20eb34c9a8`, including `a_target_that_is_no_arrow_never_reads_the_synced_tags`. `only_a_mod_arrow_without_its_texture_draws_the_missing_sprite` passes 1/1 at `bccbb728cf7ac6ea285f5916252c8f20eb34c9a8`.
- Regression filters at `bccbb728cf7ac6ea285f5916252c8f20eb34c9a8`: sunrise-sim `projectiles:: entity_nbt:: lan::entity::` 301 passed; sunrise-mod-package `content::` 97 passed.
- Static checks at `bccbb728cf7ac6ea285f5916252c8f20eb34c9a8`:
  - `python3 tools/ci/check_ignored_test_rows.py`: 0 problems.
  - `tools/ci/check_launcher_mirrors.py`: passed.
  - `tests/test_test_areas.py`: 23 tests OK.
- Negative control, run before the merge (at `763dd19dea1c67b83db7fa9cf139e569fbc1614d`): with this head's tests over the previous head's `loaded_pass.rs`, `object_memory.rs`, `persist.rs` and `potions_server.rs`, both new client dailies fail. The UUID 10 dart saved UUID 11's `data`, and `/data get` read none. The pig glowed.
- Perf: this PR claims no measurable tick or frame cost, so it gives no before-and-after measurement. The reason is structural:
  - A stock non-spectral arrow's `is_spectral_arrow` runs the same predicate as the merge base and never reaches the mod check.
  - The attack check rejects non-arrows before it takes the synced-tags lock, as the base did.
  - What remains is one `Option` test per arrow in `Projectile::entity_type` and `arrow_texture`, because a mod arrow's type must differ. In the draw, it comes before the sprite hash lookup the base already did.
  - A maintainer may still ask for a measurement.
- Not run:
  - `tools/test_arrow_parity.py`: no Java on the test machine. The stock arrow tick is unchanged in this round, and the stock spectral predicate is the base's.
  - No packaged smoke test, and no in-game texture check of a custom arrow.
- Unrelated to this PR: sunrise-gameplay-common built alone does not compile `sunrise-sim` without its test features (`DrySide`). Its tests above ran with the workspace's features.
