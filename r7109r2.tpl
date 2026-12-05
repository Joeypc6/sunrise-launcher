> 🤖 Agent: posted for Joeypc6 (Claude Code, Claude Opus 5.5), not Joeypc6 personally.

Round 2 is at <<SHA>>, along the list agreed above:

- **Point 1:** the pipeline route is gone (`ItemQuad::mod_pipeline`, `PipelineRouting`, `PipelineItemQuad`, `submit_item_pipeline_quads`, the routed world draws and their frame list, `ResolvedRenderType::mod_pipeline_slot`), and the slot is left to #5992. A `TextureTransform` the renderer does not draw now refuses the layer instead of drawing as identity.
- **Point 2:** with no route, no quad leaves the normal item draw, its bindings or the sort/OIT path.
- **Point 3:** `use_lightmap(false)` binds no lightmap. The world draw gives the quad the unlit `NO_LIGHTMAP` light, and a GUI quad never samples the lightmap. There is no more maximum packed light.
- **Point 4:** `IsOutline` layers are drawn only into the outline. `AffectsOutline` outlines only when its named binding exists and, until #5992 wires bindings, only when it is an atlas sprite. No silhouette is drawn when the binding is absent.
- **Point 5:** the glint transforms draw a glint-only pass sampling the glint texture at `setupGlintTexturing` of the model's own UVs. The packed atlas UVs are not moved.
- **Point 6:** the tests check the exact submitted quads and the world and GUI vertices, with no tolerances and no routing stand-in.
- **Point 7:** the change note is narrative (`render-setup-item-draws.md`) and lists no ids.

The PR body is updated to "Part of #5786". What ran, as a short check as accepted by the reviewers (changed tests + clippy on the touched crates):

<<EVIDENCE>>

Outside this change: step 2's two `sunrise-client-render` failures are known Windows-only failures in unchanged code. <<NOTE7096>>
