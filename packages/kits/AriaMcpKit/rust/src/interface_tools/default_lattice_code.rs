//! `DEFAULT_LATTICE_CODE`: the unclassified-content sentinel.

/// The canonical unclassified-content sentinel passed to the capture seam.
/// Matches the "000" that GeniusLocusKit's capture seam treats as its
/// unclassified sentinel. The seam classifies the
/// content when it sees this sentinel (one-door principle). The value is
/// "000", the UDC root: under the LatticeLib Code grammar the three-digit root
/// is the unresolved sentinel, and "000.000" would name a child node.
// pub(crate) so the v2 data-mobility lower can read the same constant
// without duplicating it: one definition, both routes agree.
pub(crate) const DEFAULT_LATTICE_CODE: &str = "000";
