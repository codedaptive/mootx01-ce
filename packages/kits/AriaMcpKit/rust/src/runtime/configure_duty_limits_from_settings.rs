use std::sync::Arc;

/// Install the host's duty limits on `handle` from the settings directory
/// (`config_dir`, else the product configuration directory). Called by every
/// host that pays a duty: the resident, `dream`, `drain`.
pub fn configure_duty_limits_from_settings(
    coord: &Arc<std::sync::Mutex<genius_locus_kit::EstateCoordinator>>,
    handle: &genius_locus_kit::EstateHandle,
    config_dir: Option<&std::path::Path>,
) {
    let owned;
    let dir: &std::path::Path = match config_dir {
        Some(dir) => dir,
        None => { owned = moot_product_identity::storage::configuration_directory(); &owned }
    };
    let settings = moot_product_identity::settings::load(dir);
    if let Ok(mut coord) = coord.lock() {
        coord.configure_duty_limits(
            handle,
            genius_locus_kit::brain::duty_queue::DutyLimits::from_settings(&settings),
        );
    }
}
