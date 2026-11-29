Title: Built-in JEI: ghost ingredient handlers (drag a list item onto a mod's filter slot)
> 🤖 Filed by Joeypc6's AI agent (Claude Code), not by Joeypc6.

## What's missing

Java JEI's `IGhostIngredientHandler` lets a mod screen accept an ingredient dragged from JEI's list onto a "ghost" slot (a filter, a pattern input, a config slot): JEI highlights the targets during the drag and hands the dropped ingredient to the mod, which sets the slot (usually by sending its own payload; nothing is taken from the player). The built-in JEI has no ghost targets, so a list item can't be dropped on a mod's slot.

## Who needs it

Any mod with filter or pattern slots: an ME interface's config slots, a pattern encoder's inputs, a machine's item filter. Without it the player has to hold the real item to set a filter.

## Where on main (826b327b6c)

`extras/mods/jei/src/api/gui.rs` (`GuiContainerHandler`, line 103: `extra_areas`, `clickable_areas`, `ingredient_under_mouse`) and `api/registration.rs` (`GuiHandlerRegistration`, line 209) have no ghost target method. No drag code is in `src/gui.rs`. Only the language file mentions it (`assets/jei/lang/en_us.json`: `key.jei.quickMove`, "Quick Move Ghost Item").

## Proposal

```rust
pub trait GhostIngredientHandler: Send + Sync {
    /// The places on `screen` that take `ingredient` now (JEI asks once when a drag starts).
    fn targets(&self, screen: &ScreenView<'_>, ingredient: &TypedIngredient) -> Vec<GhostTarget>;
    /// Called once when the drag is released over target `id`.
    fn accept(&self, host: &mut dyn ClientHost, id: u32, ingredient: &TypedIngredient);
}
pub struct GhostTarget { pub area: Rect2i, pub id: u32 }
// GuiHandlerRegistration::add_ghost_ingredient_handler("mymod:filter", Arc::new(MyHandler));
```

JEI draws the dragged ingredient under the pointer and outlines the targets (the hovered one lit), as Java JEI does. A port already ships the same behaviour as a JEI-side API, so the UI part is known to work on Sunrise.
