Title: Built-in JEI: drawable helpers for categories (sprites, animated progress, tick timers)
> 🤖 Filed by Joeypc6's AI agent (Claude Code), not by Joeypc6.

## What's missing

`RecipeCategory::draw` hands a `DrawContext` and `gui_ticks`, so every category draws its own arrows and progress bars by hand. Java JEI gives categories `IGuiHelper`: `createDrawable(texture, u, v, w, h)`, `createAnimatedDrawable(drawable, ticksPerCycle, StartDirection, inverted)`, `createTickTimer`, `getSlotDrawable`, `createBlankDrawable`, recipe arrows and flames. Without them each mod reimplements the same animation maths (fill from the left over the cooking time, a flame burning down from the top, an energy bar draining), and they drift apart.

## Where on main (826b327b6c)

`extras/mods/jei/src/api/recipe.rs`: `RecipeCategory::draw` (line 385) receives `&mut dyn DrawContext`, the origin, the mouse and `gui_ticks`, and nothing else. No `Drawable`, animated drawable or tick timer type exists in `extras/mods/jei/src/api`.

## Proposal

A small helper set on the plugin side, mirroring `IGuiHelper`:

```rust
pub struct Drawable { pub sprite: String, pub uv: [f32; 4] }           // a GUI atlas sprite part
pub enum StartDirection { Top, Bottom, Left, Right }
pub fn draw_animated(draw: &mut dyn DrawContext, d: &Drawable, at: [f32; 2], gui_ticks: i32,
                     ticks_per_cycle: u32, start: StartDirection, inverted: bool);
pub fn draw_recipe_arrow(draw: &mut dyn DrawContext, at: [f32; 2], progress: Option<f32>);
pub fn draw_flame(draw: &mut dyn DrawContext, at: [f32; 2], burn_left: f32);
```

`mymod:grinder` then draws its progress as `draw_animated(&GRINDER_ARROW, [24.0, 18.0], gui_ticks, 200, Left, false)`.
