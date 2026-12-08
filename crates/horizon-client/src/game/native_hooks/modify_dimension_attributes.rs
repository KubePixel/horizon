use super::*;

impl Game<'_> {
    /// The `(attribute id, JSON value)` pairs mods set on the dimension type `dimension_type` at a
    /// world's open. Server-side.
    pub(in crate::game) fn native_modify_dimension_attributes(
        &mut self,
        dimension_type: &str,
        attributes: &mut Vec<(String, String)>,
    ) {
        self.fire_modify_dimension_attributes(dimension_type, attributes);
    }
}
