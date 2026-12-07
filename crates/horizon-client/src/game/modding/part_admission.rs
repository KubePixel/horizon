//! Convert collected Part refusals into the normal startup error.
pub(in crate::game) fn admit_parts(mods: &[mod_api::ModEntry]) -> crate::Result<()> {
    super::api_values::install_parts(mods)
        .map_err(|refused| format!("Mod parts refused:
{}", refused.join("
")))?;
    // A mod that clashes with an earlier one (a recipe type both register) was rolled back; it
    // is left out whole: no dispatch, no declarations, no files. The others load.
    let platform = horizon_engine_slots::platform().map_err(|e| e.to_string())?;
    for (id, reason) in (platform.conflicting_mods)() {
        horizon_client::mod_content::disable_mod(&id, &reason);
        mod_api::__private::set_mod_enabled(&id, false);
    }
    Ok(())
}
