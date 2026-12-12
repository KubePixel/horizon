//! The `health_hearts` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The local player's heart row, once a frame the HUD draws the health rows (not under F1,
    /// in creative or spectator mode, or when `health_hud` answered), on the client: vanilla's
    /// `Hud.extractHearts` and its arguments this frame. `x_left` and `y_line_base` are the
    /// bottom row's left edge and top, `row_height` the pixels between rows, `offset_index`
    /// the container regeneration lifts 2 px this tick (-1 for none); `max_health`, and
    /// `current_health`, `old_health` (the health of a second ago, drawn while `blink`) and
    /// `absorption` in half hearts, rounded up; `inputs` the frame's health inputs (heart type,
    /// hardcore). Set `draws` to draw your hearts in their place, between the armour and food
    /// rows: vanilla's hearts, and their random low-health jiggle, are skipped; armour, food and
    /// air stay vanilla's. The first mod to answer wins. Nothing set draws vanilla's.
    #[hook(
        side = "client",
        contract = "replace",
        out = "draws",
        neoforge = "RenderGuiLayerEvent.Pre"
    )]
    fn health_hearts(
        inputs: &mod_api::client::hud_layout::HealthInputs,
        x_left: i32,
        y_line_base: i32,
        row_height: i32,
        offset_index: i32,
        max_health: f32,
        current_health: i32,
        old_health: i32,
        absorption: i32,
        blink: bool,
        draws: &mut Option<Vec<GuiDraw>>,
    );
}
