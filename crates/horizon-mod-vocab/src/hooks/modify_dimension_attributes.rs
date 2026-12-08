//! The `modify_dimension_attributes` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The environment attributes a mod sets on the dimension type `dimension_type`
    /// (`minecraft:overworld`, `minecraft:the_nether`, `minecraft:the_end`, a data pack's or
    /// another mod's type) while a world opens, before its players join (Fabric's
    /// `DimensionEvents.MODIFY_ATTRIBUTES`). Push `(attribute, value)` to `attributes`: an
    /// attribute id such as `minecraft:gameplay/water_evaporates` or `minecraft:visual/sky_color`
    /// and its value as the JSON a dimension type file writes (`true`, `4.0`, `"#ff0000"`). Each
    /// replaces the type's own value; a later push for the same attribute wins. Asked once per
    /// world open for each type a level of the world uses. The server's gameplay, the single
    /// player's sky and fog, and the dimension type synchronized to joining clients read the new
    /// values. A value that is not JSON is skipped with a warning, and a type whose edited
    /// attributes the game refuses keeps its own. Server-side.
    #[hook(
        side = "server",
        contract = "collect",
        out = "attributes",
        neoforge = "none (NeoForge has no such event)",
        fabric = "DimensionEvents.MODIFY_ATTRIBUTES"
    )]
    fn modify_dimension_attributes();
}
