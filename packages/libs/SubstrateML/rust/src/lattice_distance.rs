// lattice_distance.rs
//
// Lattice distance per cookbook § 8.3.
//
// This root is over 150 lines only because of its inline tests.

mod lattice_anchor_str;
mod lattice_anchor_str_impl;
mod lattice_distance_impl;
mod udc_tree_distance;
mod udc_tree_distance_impl;
mod wikidata_adjacency_provider;
mod wikidata_graph_distance;
mod wikidata_graph_distance_impl;

pub use lattice_anchor_str::LatticeAnchorStr;
pub use udc_tree_distance::UDCTreeDistance;
pub use wikidata_adjacency_provider::WikidataAdjacencyProvider;
pub use wikidata_graph_distance::WikidataGraphDistance;

// ============================================================
// Combined lattice distance
// ============================================================

pub struct LatticeDistance;

#[cfg(test)]
use std::collections::HashSet;

// ============================================================
// Tests
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    /// Synthetic adjacency provider for tests.
    struct MockGraph {
        adj: HashMap<u64, HashSet<u64>>,
    }

    impl MockGraph {
        fn new() -> Self {
            Self { adj: HashMap::new() }
        }
        fn edge(&mut self, a: u64, b: u64) -> &mut Self {
            self.adj.entry(a).or_default().insert(b);
            self.adj.entry(b).or_default().insert(a);
            self
        }
    }

    impl WikidataAdjacencyProvider for MockGraph {
        fn neighbors(&self, qid: u64) -> HashSet<u64> {
            self.adj.get(&qid).cloned().unwrap_or_default()
        }
    }

    #[test]
    fn udc_identical_zero() {
        assert_eq!(UDCTreeDistance::distance("004.42", "004.42"), 0.0);
    }

    #[test]
    fn udc_shared_prefix() {
        // "004.42" vs "004.5": lcp = "004.", len 4. len(a)=6, len(b)=5.
        // raw = (6-4) + (5-4) = 3. divisor = max(6,5) = 6. d = 3/6 = 0.5.
        let d = UDCTreeDistance::distance("004.42", "004.5");
        assert!((d - 3.0 / 6.0).abs() < 1e-9);
    }

    #[test]
    fn udc_no_common_prefix() {
        // "004" vs "37": lcp = "", raw = 3 + 2 = 5, divisor = max(3,2) = 3.
        // The raw formula gives 5/3 ≈ 1.667, but UDCTreeDistance clamps to
        // [0, 1] before returning because CompositeDistance.distance requires
        // a normalized [0, 1] component (enforced via precondition). Result: 1.0.
        let d = UDCTreeDistance::distance("004", "37");
        assert_eq!(d, 1.0, "clamped to [0,1]: raw 5/3 ≈ 1.667 → 1.0");
    }

    #[test]
    fn udc_no_prefix_equal_length_clamped_to_one() {
        // Two strings with no common prefix and equal length produce raw = 2.0
        // (the maximum of the unnormalized formula). After clamping, must return
        // 1.0, not 2.0. Feeding 2.0 into CompositeDistance would trip its
        // precondition(latticeDistance <= 1.0) invariant.
        let d = UDCTreeDistance::distance("abc", "xyz");
        assert_eq!(d, 1.0,
            "no-common-prefix equal-length case must clamp to 1.0, not 2.0");
    }

    #[test]
    fn udc_bounded_unit() {
        // Pairs where d ∈ [0.0, 1.0] (shared prefix keeps raw ≤ max_len).
        // Note: pairs with no common prefix and len_a ≠ len_b can exceed 1.0
        // per the reference formula — those are excluded from this bounded check.
        let pairs: &[(&str, &str)] = &[
            ("004.42", "004.5"),  // d = 0.5
            ("", "004"),          // max=3, raw=3, d=1.0
            ("004.42", ""),       // max=6, raw=6, d=1.0
            ("004", "004.42"),    // lcp="004", raw=0+3=3, max=6, d=0.5
            ("004.42", "004.42"), // identical → 0.0
        ];
        for &(a, b) in pairs {
            let d = UDCTreeDistance::distance(a, b);
            assert!(
                (0.0..=1.0).contains(&d),
                "d={} for ({}, {}) is out of [0,1]",
                d, a, b
            );
        }
    }

    #[test]
    fn udc_empty_strings() {
        assert_eq!(UDCTreeDistance::distance("", ""), 0.0);
    }

    #[test]
    fn wikidata_identical_zero() {
        let g = MockGraph::new();
        assert_eq!(
            WikidataGraphDistance::distance(11_111, 11_111, &g, 4),
            0.0
        );
    }

    #[test]
    fn wikidata_null_qid_max_distance() {
        let g = MockGraph::new();
        assert_eq!(WikidataGraphDistance::distance(0, 11_111, &g, 4), 1.0);
        assert_eq!(WikidataGraphDistance::distance(11_111, 0, &g, 4), 1.0);
    }

    #[test]
    fn wikidata_distance_1_hop() {
        let mut g = MockGraph::new();
        g.edge(11_111, 22_222);
        // path length = 1; d = 1 - exp(-1/3) ≈ 0.2835.
        let d = WikidataGraphDistance::distance(11_111, 22_222, &g, 4);
        let expected = 1.0 - (-1.0 / 3.0_f64).exp();
        assert!((d - expected).abs() < 1e-9);
    }

    #[test]
    fn wikidata_distance_3_hop() {
        let mut g = MockGraph::new();
        g.edge(1, 2).edge(2, 3).edge(3, 4);
        // shortest path 1→4 is length 3; d = 1 - exp(-1) ≈ 0.6321.
        let d = WikidataGraphDistance::distance(1, 4, &g, 4);
        let expected = 1.0 - (-1.0_f64).exp();
        assert!((d - expected).abs() < 1e-9);
    }

    #[test]
    fn wikidata_distance_beyond_depth_returns_max() {
        let mut g = MockGraph::new();
        g.edge(1, 2).edge(2, 3).edge(3, 4).edge(4, 5).edge(5, 6);
        // Path 1→6 has length 5; max_depth = 4 ⇒ unreachable ⇒ 1.0.
        assert_eq!(WikidataGraphDistance::distance(1, 6, &g, 4), 1.0);
    }

    #[test]
    fn lattice_combined_reflexive() {
        let g = MockGraph::new();
        let a = LatticeAnchorStr::new("004.42", 11_111);
        let d = LatticeDistance::distance(&a, &a, &g, 0.5, 0.5);
        assert!(d.abs() < 1e-9);
    }

    #[test]
    fn lattice_combined_weighted() {
        let mut g = MockGraph::new();
        g.edge(11_111, 22_222);
        let a = LatticeAnchorStr::new("004.42", 11_111);
        let b = LatticeAnchorStr::new("004.5", 22_222);
        let d_udc = UDCTreeDistance::distance("004.42", "004.5");
        let d_qid = WikidataGraphDistance::distance(11_111, 22_222, &g, 4);
        let expected = 0.5 * d_udc + 0.5 * d_qid;
        let d = LatticeDistance::distance(&a, &b, &g, 0.5, 0.5);
        assert!((d - expected).abs() < 1e-9);
    }
}
