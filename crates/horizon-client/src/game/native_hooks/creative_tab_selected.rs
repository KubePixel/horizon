use super::*;

impl Game<'_> {
    /// The creative screen switched to tab `tab` (its id) from `previous`
    /// (`CreativeModeInventoryScreen.selectTab`). It only hears. Client-side.
    pub(in crate::game) fn native_creative_tab_selected(&self, tab: &str, previous: Option<&str>) {
        self.fire_creative_tab_selected(tab, previous);
    }
}
