use crate::server::RuntimeEstate;

use super::run_mounted;

/// Run the server to completion with no mounted estates. See `run_mounted`,
/// which this calls with an empty mount list.
pub fn run(
    banner: &str,
    version_skew: &str,
    update_advisory: Option<crate::dispatcher::UpdateAdvisoryProvider>,
    estate: RuntimeEstate,
    install_recall_settings: bool,
    now_ms: i64,
) {
    run_mounted(banner, version_skew, update_advisory, estate, install_recall_settings, Vec::new(), now_ms);
}
