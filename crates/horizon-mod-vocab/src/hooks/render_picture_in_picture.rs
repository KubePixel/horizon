//! The `render_picture_in_picture` hook.

pub trait Hooks {
    /// Draw one picture-in-picture element (see `register_picture_in_picture_renderers`) into its
    /// texture, asked when a screen draws the element: `element` names the type and holds its
    /// state, `size` is the rectangle's width and height in GUI pixels, and `draw` is a
    /// `WorldDrawContext` whose coordinates are GUI pixels around the rectangle's centre (x right,
    /// y down, z toward the viewer). Every mod is asked: ignore other types. Client-only,
    /// noncancellable.
    #[hook(
        side = "client",
        contract = "listen",
        neoforge = "none (RegisterPictureInPictureRenderersEvent: elements render off-screen and composite into the GUI, but draw only plain lines and quads; models, text and atlas textures are not yet submittable)",
        cancellable = false
    )]
    fn render_picture_in_picture();
}
