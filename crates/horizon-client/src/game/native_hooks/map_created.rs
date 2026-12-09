use super::*;

impl Game<'_> {
    /// A new map's data was stored as map `id`, centred on `center` at `scale` in `dimension`
    /// (`MapItemSavedData.createFresh`). Server-side.
    pub(in crate::game) fn native_map_created(
        &mut self,
        id: i32,
        center: [i32; 2],
        scale: u8,
        dimension: &str,
    ) {
        self.fire_map_created(id, center, scale, dimension);
    }

    /// `native_map_created` for map `id` just stored, when a mod listens.
    pub(in crate::game) fn map_created(&mut self, id: i32) {
        if !mod_api::__private::listened(mod_api::HookId::MapCreated) {
            return;
        }
        let Some(map) = self.maps.data.get(&id) else {
            return;
        };
        let (center, scale, dimension) = (map.center, map.scale, map.dimension.clone());
        self.native_map_created(id, center, scale, &dimension);
    }
}
