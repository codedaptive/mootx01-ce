// lattice_distance/lattice_anchor_str.rs
//
// `LatticeAnchorStr`: Lattice anchor with UDC string and optional Wikidata Q-ID.

/// Lattice anchor with UDC string and optional Wikidata Q-ID.
/// (Distinct from the packed 16-byte form used in verbs.rs;
/// the distance reference works on the rich string form so it
/// can be tested directly with human-readable UDC codes.)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LatticeAnchorStr {
    pub udc: String,
    pub qid: u64, // 0 = null
}
