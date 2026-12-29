// autonomic_governor/topology_drawer_sensitivity.rs
//
// The `topology_drawer_sensitivity` function.

use super::sensitivity_spelling::sensitivity_spelling;

/// A drawer's sensitivity spelling on the snapshot, read up.
pub(super) fn topology_drawer_sensitivity(drawer: &locus_kit::drawer::Drawer) -> &'static str {
    sensitivity_spelling(drawer.adjective_sensitivity_read_up())
}
