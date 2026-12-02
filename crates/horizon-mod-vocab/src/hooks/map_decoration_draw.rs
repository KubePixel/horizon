//! The `map_decoration_draw` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A decoration of a mod's `map_decoration_types` type is about to be drawn on a map held in
    /// hand or in an item frame (`IMapDecorationRenderer.render`, from
    /// `RegisterMapDecorationRenderersEvent`): `decoration` is its type id (`mymod:treasure`),
    /// `x` and `y` its place in half map pixels, `rot` its turn (0 to 15, 22.5 degree steps),
    /// `name` its label when it has one, `in_frame` whether the map is in an item frame. The
    /// drawing context's origin is the decoration's centre on the map, turned by `rot`, one unit
    /// a map pixel (the map is 128 wide, y down), and it draws on the map's surface. Draw the
    /// decoration with it and set `canceled` to keep vanilla's sprite out (and its label). Asked
    /// every frame the map is drawn, for each decoration of a mod's type only. Client-side;
    /// the cartography table's screen keeps the sprite.
    #[hook(
        side = "client",
        contract = "cancel",
        out = "canceled",
        neoforge = "RegisterMapDecorationRenderersEvent",
        cancellable = false
    )]
    fn map_decoration_draw(
        draw: &mut dyn DrawContext,
        decoration: &str,
        x: i32,
        y: i32,
        rot: i32,
        name: Option<&str>,
        in_frame: bool,
        canceled: &mut bool,
    );
}
