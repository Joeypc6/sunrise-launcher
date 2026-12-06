🤖 Agent: posted for Joeypc6 (Claude Code, Claude Opus 5.5), not Joeypc6 personally.

@Nugwa628, some context from when we held this, since the questions overlap with what #7109's review covered. The decisions themselves are the maintainers'; this is only what we know from that round.

**1. Wire or remove.** The latest maintainer statement leans toward removal for special items. Point 1 of the #7109 review (https://github.com/sunrise-org/sunrise/pull/7109#pullrequestreview-6098537701) says special items are meant to keep translucency, layering and UV offset only, "with the custom `RenderSetup` pipeline slot removed (#5992)". #5992 itself is still open and, as far as we know, nothing has been decided on it since. So your use case in #5992 is the right place to get that answered first.

**2. Bindings and validation.** Your proposal answers the points #7109 was faulted on:
- the route skipped normal binding validation and carried none of the setup's texture or lightmap bindings (point 2);
- other draws or vertex formats fell back to the ordinary item shader without saying so (point 1);
- `use_lightmap(false)` still sampled the lightmap (point 3). Binding `Sampler2` only with `use_lightmap` fixes that by construction.

Validating at resolve and failing with `RenderTypeError::Invalid` is what we would have needed to keep the route in #7109.

**3. Sort/OIT.** Two of #7109's failures were the late route: a pipeline with no depth/stencil state passed the check, then its run was skipped after the quad had already left the normal item draw, so the item vanished; and translucent quads left the item display's sort and OIT path. Keeping routed quads in the item display's own queue and refusing at resolve covers both. Refusing custom translucent layers under Improved Transparency in the first PR would keep it smaller, but that is the maintainers' call.

**4. Entity layers.** We agree with a separate issue: `model_part` taking a render type and `DrawBindings` is a new mod-API parameter, not a stored setting going unused.

We have no unpushed work on this and won't touch `item_render.rs` while you hold it.
