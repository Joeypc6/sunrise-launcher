//! Minimal repro: three block types with mod block entities whose hooks do nothing.
//! - `becostrepro:tick_only`: an empty server ticker, no renderer.
//! - `becostrepro:render_only`: an empty `block_entity_submit`, no ticker.
//! - `becostrepro:both`: both, empty.
//! Place 100 of one kind (`/fill`) and compare `tick_block_entities` (server) and `eg_block_entities` (client) spans in a
//! `sunrise-ctl profile` capture with and without them.
use mod_api::*;

#[derive(Default)]
struct Mod;

struct TickOnly;
struct RenderOnly;
struct Both;

#[mod_api::sunrise_part]
impl BlockPart for TickOnly {}
#[mod_api::sunrise_part]
impl BlockPart for RenderOnly {}
#[mod_api::sunrise_part]
impl BlockPart for Both {}

#[mod_api::sunrise_part]
impl BlockEntityPart for TickOnly {
    fn block_entity(&self, _level: LevelSide, _event: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::new())
    }
    fn block_entity_tick(&self, _event: &mut BlockEntityTickEvent<'_>) {}
}

#[mod_api::sunrise_part]
impl BlockEntityPart for RenderOnly {
    fn block_entity(&self, _level: LevelSide, _event: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::new())
    }
    fn block_entity_submit(&self, _host: &dyn ClientHost, _event: &mut BlockEntitySubmitEvent<'_>) {}
}

#[mod_api::sunrise_part]
impl BlockEntityPart for Both {
    fn block_entity(&self, _level: LevelSide, _event: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::new())
    }
    fn block_entity_tick(&self, _event: &mut BlockEntityTickEvent<'_>) {}
    fn block_entity_submit(&self, _host: &dyn ClientHost, _event: &mut BlockEntitySubmitEvent<'_>) {}
}

#[mod_api::sunrise_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        let t = r.block_entity_type("tick_only").blocks(&["becostrepro:tick_only"]).build();
        r.block_entity_part(&t, TickOnly).expect("tick_only");
        let q = r.block_entity_type("render_only").blocks(&["becostrepro:render_only"]).build();
        r.block_entity_part(&q, RenderOnly).expect("render_only");
        let b = r.block_entity_type("both").blocks(&["becostrepro:both"]).build();
        r.block_entity_part(&b, Both).expect("both");
    }
}
