> 🤖 Opened by Joeypc6's AI agent (Claude Code, Claude Opus 5.5), not by Joeypc6 personally.

## What and why

Part of #5786 (follow-up of #5682). On main, a custom `RenderSetup` submitted through `SpecialModelSubmitOptions::with_render_type(SpecialModelRenderType::Custom(..))` reaches the item quads only for translucency, `LayeringTransform` and `TextureTransform::Offset`. This PR draws three more of its settings, as vanilla 26.3's `RenderType.draw` and `OutlineBufferSource.getBuffer` apply them:

- `use_lightmap`: a render type without it binds no lightmap (`RenderType.draw` binds `Sampler2` only with `useLightmap`). The quad is marked `ItemQuad::no_lightmap`. A world draw gives it the unlit `NO_LIGHTMAP` light (`light.z = 2`, which `entity.wgsl` leaves unlit), and a GUI draw never samples the lightmap for it. It is not drawn at maximum packed light.
- `outline` (`RenderType.isOutline` / `RenderType.outline()`, `ResolvedRenderType::outline`, `RenderTypeOutline`): an `IsOutline` layer is drawn only into a glowing item's outline, never as colour. An `AffectsOutline` layer outlines only when its named texture binding (`Sampler0` unless named) exists. While render type texture bindings wait on #5992, that binding must also be an atlas sprite. The outline pass draws untransformed UVs, as `RenderTypes.outline` has `DEFAULT_TEXTURING`. A `None` layer, or an `AffectsOutline` layer without its binding, adds nothing.
- `texture_transform` `Glint` / `EntityGlint` / `ArmorEntityGlint`: a glint-only pass samples the glint texture at `TextureTransform.setupGlintTexturing` of the model's own UVs, at scales 8, 0.5 and 0.16 (`ItemQuad::glint_scale`, `Glint::for_item_quad`). The packed atlas UVs are not moved. `Offset` still moves the atlas UVs. A `TextureTransform` the renderer does not draw refuses the layer at submission (`item_texture_transform`) instead of drawing it as identity.

Not in this PR: `RenderSetup.pipeline` naming a mod pipeline. Item quads keep the item shaders. A full route needs the setup's texture and lightmap bindings, validation and the item display's sort/OIT path, which waits on #5992's decision, as agreed in review.

Draws with no custom render type do no new work: each per-layer check is an `Option` test on `layer.render_type`, and the glint clock is read only for a glint transform.

**Behaviour change for mods**: `RenderSetup::new` keeps vanilla's builder defaults, `use_lightmap` false and `outline` `None`. A custom render type that set neither is now unlit and does not glow. The change note says to call `.use_lightmap(true)` for quads lit by the world, and `.outline(OutlineProperty::AffectsOutline { texture: None })` with a `Sampler0` atlas-sprite binding for a layer that should glow.

Files:
- `crates/sunrise-client-render/src/mod_pipelines.rs`: `ResolvedRenderType::uses_lightmap` and `outline`, `RenderTypeOutline`, and tests. `entity.wgsl`: the `NO_LIGHTMAP` light.
- `crates/sunrise-client/src/item_render.rs`, `item_render/gui.rs`, `special.rs`, `registered_special.rs`: `ItemQuad::no_lightmap` and `glint_scale`, the glint-only pass, the outline layers, the refused transform. `item_render/glint_tests.rs`: tests.
- `crates/sunrise-client-gameplay/src/game/interface/item_draw.rs`: the world draw's unlit light and the dropped-item outline.
- `crates/sunrise-mod-vocab/src/client/render_pipeline.rs`: rustdoc on `RenderSetup`'s fields. `crates/sunrise-mod-vocab/changes/render-setup-item-draws.md`: a narrative change note (no surface id changes).
- `docs/modding/src/how-to/client/special-item-renderers.md`: what a custom render type's setup does to the submitted quads.

## Kind

- [x] feature: something new for players (listed under New in the release notes)

## Layer

Client renderer (`sunrise-client-render`, `sunrise-client-lib`'s `item_render`, `sunrise-client-gameplay`). Mod API vocab: rustdoc and a change note only, no signature change.

## Vanilla reference

- `RenderType.draw` (`Sampler2` only with `useLightmap`, `TextureTransform.createMatrix` as the texture matrix), `RenderSetup.builder` defaults.
- `TextureTransform.GLINT_TEXTURING` / `ENTITY_GLINT_TEXTURING` / `ARMOR_ENTITY_GLINT_TEXTURING` (`setupGlintTexturing` with scales 8, 0.5, 0.16).
- `OutlineBufferSource.getBuffer`, `RenderSetup.OutlineProperty` (`NONE`, `IS_OUTLINE`, `AFFECTS_OUTLINE`), `RenderType.outline()`, `RenderTypes.outline`.

## Self-check

Short check as accepted by the reviewers: changed tests + clippy on the touched crates; the full `pr_ready --quick` block follows as a comment.

<<EVIDENCE>>

Outside this change: step 2's failures are `sunrise-client-render`'s `glsl_spirv_dump_matches_the_committed_fixture` and `light_reads_follow_vanilla_storage`, known Windows-only failures in unchanged code. <<NOTE7096>>

- New and changed tests, each checking the exact submitted quads or vertices:
  - `sunrise-client-lib` `item_render::glint_tests::a_render_types_texture_transform_reaches_the_submitted_quads`: `Offset` moves the atlas UVs; a glint transform draws a glint-only pass with untouched atlas UVs and the glint texture sampled at `setupGlintTexturing` of the model's own UVs, in the world and in the GUI.
  - `item_render::glint_tests::every_texture_transform_maps_to_its_item_draw`: every transform maps to the matrix `RenderType.draw` sets.
  - `item_render::glint_tests::a_render_type_without_a_lightmap_draws_its_quads_unlit`: the no-lightmap mark, and the world draw's `NO_LIGHTMAP` light.
  - `item_render::glint_tests::a_glowing_items_outline_follows_each_layers_render_type`: each outline case above, including a missing binding and a non-atlas mask.
  - `item_render::gui::tests::a_gui_quad_without_a_lightmap_never_samples_it`.
  - `sunrise-client-render` `mod_pipelines::tests::a_render_types_lightmap_and_outline_follow_its_setup` and `custom_render_types_validate_resolve_and_reject_stale_handles`; `gfx::inter_stage_tests` (the shader change stays inside the inter-stage limit).
- rustfmt --edition 2024 was run on every changed .rs file.

Tried in game: no.
