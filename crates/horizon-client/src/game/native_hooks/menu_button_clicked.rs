use super::*;

impl Game<'_> {
    /// Player `player` pressed button `id` of mod menu type `menu`, open as window `window`
    /// with no block behind it (`clickMenuButton`). No player state is swapped in.
    pub(in crate::game) fn native_menu_button_clicked(
        &mut self,
        menu: &str,
        player: u128,
        window: i32,
        id: i32,
    ) {
        self.fire_menu_button_clicked(menu, player, window, id);
    }
}
