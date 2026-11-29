> 🤖 Agent: posted for Joeypc6 (Claude Code, Claude Opus 5.5), not Joeypc6 personally.

**Three breaking API changes the ruled primitives turned out to need.** None of them is written into the PR until you rule.

1. **The P9 widenings remove two traits.**
   - On a client, the handle that the widened reads take couldn't be obtained:
     - `experience_orb` is in `EntitiesServerHost`;
     - `merchant` is in `MerchantsServerHost`;
     - `item_entity` answers `None` on a client.
   - We move `experience_orb` to `EntitiesHost` and `merchant` to a new both-sides `MerchantsHost`, and make `item_entity` answer on a client.
   - That leaves `EntitiesServerHost` and `MerchantsServerHost` empty, so we remove them.
   - Migrate: calls through `host.` are unchanged. Code that names either trait (a `use`, or `EntitiesServerHost::experience_orb(host, ..)`) names `EntitiesHost` or `MerchantsHost` instead.
   - Alternative: keep both server traits as empty supertraits for one release. Which do you want?
2. **P5's option structs become `#[non_exhaustive]`.**
   - `ClientInputOptions`, `ClientGraphicsOptions`, `ClientGuiOptions`, `ClientChatOptions` and `ClientAudioOptions` gain the missing vanilla `Options` fields, as ruled.
   - Mods now read them, change fields and pass them to the new setters, so we make them `#[non_exhaustive]`.
   - Migrate: a mod that built one with a struct literal gets it from the getter and changes fields.
   - Alternative: keep them exhaustive and add the fields. That also breaks literal construction, today and at every later field.
3. **`BlockBreakingState::Breaking` gains `ticks: f32`** (`MultiPlayerGameMode.destroyTicks`) and becomes a `#[non_exhaustive]` variant. The field is appended at the end of the wire layout.
   - Migrate: a mod that built `Breaking` or matched every field adds `..`.
