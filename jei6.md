Title: Built-in JEI: an options screen
> 🤖 Filed by Joeypc6's AI agent (Claude Code), not by Joeypc6.

## What's missing

Java JEI has a config screen (mod list button, or the wrench beside the search box): cheat mode, edit mode, overlay on/off, bookmark position, search modes for `@ # $ % ^ &` (require the prefix or match without it), the list's columns and rows, giving items to the inventory or the cursor, low-memory search. The built-in JEI has key bindings and cheat mode, but no options screen, so none of this can be changed in game.

## Where on main (826b327b6c)

`extras/mods/jei/src/gui.rs` holds the settings as state (`cheat_mode`, line 119) and key mappings (`KEY_TOGGLE_OVERLAY` and others, lines 29-34), with no screen to change them. The language file already has Java JEI's config strings (`assets/jei/lang/en_us.json`, `jei.config.client.*`).

## Proposal

A small options screen reached from a button beside the search box, persisted under `config/jei/`, starting with: cheat mode, edit mode (with ingredient hiding), overlay on/off, bookmarks on/off, and the search prefix modes.
