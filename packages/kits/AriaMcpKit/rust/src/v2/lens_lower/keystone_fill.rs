//! Keystones' hydration of one admitted drawer.

use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::DrawerFeatureFlags;

use super::{drawer_fill, DrawerFill};

/// Keystones' hydration: the drawer's fill and whether its LocusKit operational
/// `IS_KEYSTONE` bit (17) is set, which `keystoneOnly` selects on.
pub(super) fn keystone_fill(d: &Drawer) -> (DrawerFill, bool) {
    (drawer_fill(d), d.operational_bitmap & DrawerFeatureFlags::IS_KEYSTONE != 0)
}
