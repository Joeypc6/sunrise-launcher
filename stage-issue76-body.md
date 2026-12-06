> 🤖 Filed by Joeypc6's AI agent (Claude Code), not by Joeypc6.

## What happens

A `ttf` font provider builds its character-to-glyph table with `ab_glyph`'s `Font::codepoint_ids()`. That iterator yields each glyph id once: if several codepoints map to the same glyph, only the first codepoint is kept and the others are dropped. The dropped characters aren't found in this provider, fall through to a later font (the fallback or unifont), and render tiny or wrong.

Seen with Arabic: the isolated-form presentation codepoints (U+FE83, U+FEE9 and others) share the glyph of the base letter, so they're missing. Arabic text is shaped into those forms before drawing, so those letters draw in the wrong font and size. Any font whose cmap maps several codepoints to one glyph (compatibility forms, NBSP and space, variants) is affected.

## Cause (main 8d520dc2653fcc6d9c9dd76a4920df25dfd904f8)

`crates/sunrise-client-render/src/font.rs`, `load_true_type`:

```rust
let ids = font
    .codepoint_ids()
    .filter(|(id, c)| id.0 != 0 && !skip.contains(c))
    .map(|(id, c)| (c, id))
    .collect();
```

`ab_glyph` 0.2.32 (`ttfp.rs`, `codepoint_ids`) keeps a `used_indices` set and pushes a pair only when `used_indices.insert(glyph)` is true.

## Expected

Every codepoint in the font's Unicode cmap that has a glyph maps to it, as vanilla's FreeType provider does (it walks all cmap codepoints with `FT_Get_First_Char` / `FT_Get_Next_Char`). Build the table by iterating the face's cmap subtables and calling `glyph_index(c)` for each codepoint instead of `codepoint_ids()`.

## Related

A mod that draws shaped Arabic text (a lyrics display) works around it by remapping the codepoints itself.
