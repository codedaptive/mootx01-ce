//! `fingerprint`: the review engine's estate fingerprint of chosen drawers.

use locus_kit::drawer::Drawer;

use super::drawer_input::drawer_input;
use crate::review::{estate_fingerprint, DrawerInput};

/// The engine fingerprint of the untombstoned drawers `keep` selects.
pub(super) fn fingerprint(drawers: &[Drawer], keep: impl Fn(&Drawer) -> bool) -> String {
    let inputs: Vec<DrawerInput> =
        drawers.iter().filter(|d| d.tombstoned_at.is_none() && keep(d)).map(drawer_input).collect();
    estate_fingerprint(&inputs.iter().collect::<Vec<_>>())
}

#[cfg(test)] #[path = "fingerprint_tests.rs"] mod tests;
