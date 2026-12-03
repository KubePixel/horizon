use super::*;

impl Game<'_> {
    /// The client opens mod menu type `menu` as window `window`
    /// (`IMenuTypeExtension.create`): `data` is the server's extra bytes for it, `pos` its block.
    pub(in crate::game) fn native_menu_client_open(
        &self,
        menu: &str,
        window: i32,
        pos: Option<[i32; 3]>,
        data: &Vec<u8>,
    ) {
        self.fire_menu_client_open(menu, window, pos, data);
    }
}
