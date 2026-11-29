Title: Built-in JEI: global GUI handlers (extra areas on every screen)
> 🤖 Filed by Joeypc6's AI agent (Claude Code), not by Joeypc6.

## What's missing

`GuiHandlerRegistration::add_gui_container_handler` keys handlers by one screen or menu id. Java JEI also has `IGlobalGuiHandler` (`registerGlobalGuiHandler`): a handler asked on every screen, for areas that don't belong to one menu, such as a mod's panel drawn beside any container screen, a side tab bar added to all inventories, or a HUD element that stays up while screens are open. Without it JEI's item list draws under those panels.

## Where on main (826b327b6c)

`extras/mods/jei/src/api/registration.rs`: `GuiHandlerRegistration` (line 209) stores `container_handlers: HashMap<String, ...>` keyed by `ScreenView.menu` or `ScreenView.id`, and its only entry points are `add_gui_container_handler(screen_or_menu_id, ...)` (line 218) and `add_recipe_click_area` (line 230). There is no handler asked for every screen.

## Proposal

```rust
pub trait GlobalGuiHandler: Send + Sync {
    fn extra_areas(&self, screen: &ScreenView<'_>) -> Vec<Rect2i>;
}
// GuiHandlerRegistration::add_global_gui_handler(Arc::new(MyPanels));
```

JEI merges these with the game's own `screen_exclusion` areas and the per-menu handlers. `mymod`'s side tabs then stay clear on every screen without registering each menu id.
