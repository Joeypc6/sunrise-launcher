Title: Built-in JEI: a stable API for other mods to show recipes or uses
> 🤖 Filed by Joeypc6's AI agent (Claude Code), not by Joeypc6.

## What's missing

Java JEI's runtime (`IJeiRuntime.getRecipesGui().show(focus)` and `showTypes(...)`, `IIngredientFilter.getFilterText()`) lets other mods open JEI on an ingredient or a category and read the search text: a guide book's R/U over an item, a terminal's "show recipes" button or search sync, a quest's "how to make this". The built-in JEI can do the opening, but only through functions of its `gui` module that are not part of `jei::api` and take the caller's own screen id and menu.

## Where on main (826b327b6c)

`extras/mods/jei/src/gui.rs` has `pub fn open_focus(host, focus, current_screen, current_menu)` (line 1337) and `pub fn open_categories(host, recipe_types, current_screen, current_menu)` (line 1354). They are reachable (`pub mod gui` in `lib.rs`), but they sit outside `jei::api`, need the caller to pass the screen id and menu it is on, and nothing returns the list's filter text. `JeiPlugin::on_runtime_available` (`api/mod.rs`, line 67) takes no runtime handle.

## Proposal

```rust
// On the runtime handed to plugins (JeiPlugin::on_runtime_available), or a free function:
pub fn show_recipes(host: &mut dyn ClientHost, ingredient: &TypedIngredient) -> bool;
pub fn show_uses(host: &mut dyn ClientHost, ingredient: &TypedIngredient) -> bool;
pub fn show_categories(host: &mut dyn ClientHost, types: &[RecipeTypeId]) -> bool;
/// The list's current search text (Java JEI's `IIngredientFilter.getFilterText`), for a terminal that syncs its own search with JEI's.
pub fn filter_text() -> String;
```

Each returns false when nothing matches. A guide mod calls `show_recipes(host, &TypedIngredient::Item(stack))` on R over `mymod:widget` in a guide page.
