//! `CompactEdge::edge_type_ordinal`: the ARIA edge-type string to compact ordinal map.

use super::compact_edge::CompactEdge;

impl CompactEdge {
    /// Map an ARIA edge-type string to its compact ordinal.
    pub fn edge_type_ordinal(edge_type: &str) -> u8 {
        match edge_type {
            "kgFact"      => 1,
            "association" => 2,
            "nmf_bond"    => 3,
            _             => 0,  // "tunnel" and any unrecognised type
        }
    }
}
