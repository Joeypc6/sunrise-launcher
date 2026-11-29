Title: Built-in JEI: hiding ingredients (edit mode and runtime removal)
> 🤖 Filed by Joeypc6's AI agent (Claude Code), not by Joeypc6.

## What's missing

Java JEI lets players hide ingredients from the list (the edit-mode toggle: Ctrl-click hides one, Ctrl-Shift-click every subtype; saved to `config/jei/blacklist.cfg`), and lets mods hide or show ingredients at runtime (`IIngredientManager.removeIngredientsAtRuntime` / `addIngredientsAtRuntime`, used for technical items or items unlocked by progression). The built-in JEI has neither.

## Where on main (826b327b6c)

Nothing in `extras/mods/jei/src` hides an ingredient: no edit mode, no blacklist file, no runtime add or remove. Only the language file carries Java JEI's strings for it (`assets/jei/lang/en_us.json`: `jei.config.client.advanced.itemBlacklist`, `...editModeEnabled...`, `jei.config.client.cheating.showHiddenIngredients`).

## Proposal

- Edit mode (a key or a button), Ctrl-click / Ctrl-Shift-click to hide or show again, persisted under `config/jei/`.
- On the runtime: `hide_ingredients(&[TypedIngredient])` / `show_ingredients(&[TypedIngredient])`, which update the list without a full rebuild.

`mymod:debug_marker` (a technical item that is in a creative tab for operators) is the example a mod would hide.
