use std::sync::Arc;

/// Opt-in learned FDC review. Reads metadata and hashes the installed package,
/// but no weights load until a filing duty is paid.
pub fn activate_lattice_scorer_from_settings(
    coord: &Arc<std::sync::Mutex<genius_locus_kit::EstateCoordinator>>,
    handle: &genius_locus_kit::EstateHandle,
    config_dir: Option<&std::path::Path>,
) -> Result<bool, String> {
    let owned;
    let dir = match config_dir {
        Some(dir) => dir,
        None => { owned = moot_product_identity::storage::configuration_directory(); &owned }
    };
    let Some(activation) = crate::lattice_scorer_builder::build(dir) else { return Ok(false); };
    coord.lock().map_err(|error|error.to_string())?
        .activate_lattice_scorer(handle, activation)?;
    Ok(true)
}
