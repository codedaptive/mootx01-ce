use crate::server::RuntimeEstate;

use super::{run_mounted_with, EstateMountSpec};

/// Run the server to completion with no community handler and no dispatcher
/// hook: `run_mounted_with` with `None` and a hook that does nothing, which
/// documents every parameter. The serve's manager-lane capability is dropped
/// unused, so this serve opens no manager session.
pub fn run_mounted(
    banner: &str,
    version_skew: &str,
    update_advisory: Option<crate::dispatcher::UpdateAdvisoryProvider>,
    estate: RuntimeEstate,
    install_recall_settings: bool,
    mounts: Vec<EstateMountSpec>,
    now_ms: i64,
) {
    run_mounted_with(banner, version_skew, update_advisory, estate, install_recall_settings, mounts, now_ms, None, |_, _| {});
}
