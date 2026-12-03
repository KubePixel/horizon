//! Client picture-in-picture element types.

pub trait Hooks {
    /// Register GUI picture-in-picture element types, once at client startup (NeoForge 26.3's
    /// `RegisterPictureInPictureRenderersEvent`): push the id of each type (`mymod:gear_preview`)
    /// into `event.elements`. A screen then draws an element of the type with
    /// `DrawContext::picture_in_picture`, and `Hooks::render_picture_in_picture` draws it.
    #[notes = r#"## Picture-in-picture renderers

`Hooks::register_picture_in_picture_renderers` and `Hooks::render_picture_in_picture` are the
counterpart of NeoForge 26.3's `RegisterPictureInPictureRenderersEvent`: something three-dimensional
(a model, a machine, a custom scene) drawn off-screen into a texture and shown by a screen as a
rectangle.

```rust,ignore
fn register_picture_in_picture_renderers(
    &self,
    _context: &RegistrationContext,
    event: &mut RegisterPictureInPictureRenderersEvent<'_>,
) {
    event.elements.push("mymod:gear_preview".to_string());
}

fn render_picture_in_picture(
    &self,
    _host: &dyn ClientHost,
    event: &mut RenderPictureInPictureEvent<'_>,
) {
    if event.element.kind != "mymod:gear_preview" {
        return;
    }
    // ... event.draw.lines(..), event.draw.quads(..)
}
```

A screen (vanilla's or a mod's) draws an element with `DrawContext::picture_in_picture(&element,
rect)`: the `PictureInPictureElement` names the type and carries the state (NBT) the renderer draws
from. The game makes a texture of the rectangle's size in pixels (rectangle times the GUI scale,
pooled and reused between frames, with a depth buffer of its own), asks `render_picture_in_picture`
with a `WorldDrawContext`, and draws what it took into the texture; the texture is then drawn at the
rectangle, cut by the screen's clips like any other GUI drawing.

The draw context's coordinates are GUI pixels around the rectangle's centre: x to the right, y
down, z toward the viewer within plus or minus the rectangle's longer side (the projection is
orthographic). `event.size` is the rectangle's width and height in GUI pixels. Besides plain lines and
quads, the context draws what vanilla's picture-in-picture elements do: `draw_item` (an `ItemStack`
under a row-major 3x4 transform), `draw_entity` (a living entity by type, posed and turned as
`DrawContext::entity` does, a mod entity renderer and layers included), `draw_block` (a block state
under a transform), `draw_text` (styled text in the transform's x-y plane) and `draw_sprite` (a quad
textured from an atlas sprite). The texture is transparent where nothing is drawn With no element drawn
nothing is created or drawn, and a type nobody registered refuses with
`PictureInPictureError::UnknownElement`."#]
    #[hook(
        side = "client",
        contract = "collect",
        out = "elements",
        context = "registration",
        neoforge = "RegisterPictureInPictureRenderersEvent"
    )]
    fn register_picture_in_picture_renderers();
}
