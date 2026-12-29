// infer_lattice_anchor.rs
//
// The `infer_lattice_anchor` function.

use crate::lattice_anchor::LatticeAnchorInference;

use crate::infer_lattice_anchor_with_lookup;

/// Looks up the lattice anchor for the given drawer content and
/// packages it as a substrate-shaped `LatticeAnchorInference`
/// carrying the provenance bit transition the substrate should
/// apply. Composes `eidetic_lib::lookup`.
pub fn infer_lattice_anchor(content: &str) -> LatticeAnchorInference {
    infer_lattice_anchor_with_lookup(content, eidetic_lib::lookup)
}
