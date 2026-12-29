// qid_closure.rs — Q-ID taxonomic-closure surface
//
// Loads the pinned Wikidata direct-edge graph (`QIDClosureEdges.json`) once
// per process via `include_bytes!` and exposes the TRANSITIVE ancestor closure
// of any Q-ID.
//
// `include_bytes!` gives the pinning guarantee with zero runtime I/O, the same
// artifact embedding as `fdc_runtime.rs`.
//
// The bundled artifact is a pinned, build-time, offline Wikidata snapshot of
// direct P31/P279 (instance-of / subclass-of) edges:
//
//   { "edges": { "<qid>": ["<sorted direct parent qids>", ...] }, ... }
//
// produced by the Q-ID closure ETL (EE build tooling) and checked in like the FDC
// artifacts. The runtime NEVER re-queries Wikidata — the closure is computed
// locally by BFS over these pinned edges. This keeps `ancestors` pure and
// deterministic.
//
// Artifact path is relative to this source file (include_bytes! resolves
// relative to the source file, not the crate root):
//   ../../Sources/LatticeLib/Resources/QIDClosureEdges.json
//
// FILE SIZE: over 150 lines only because of the inline tests.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

mod ancestors;
mod data_version;
mod is_available;
mod neighbors;
mod qid_int;

pub use ancestors::ancestors;
pub use data_version::data_version;
pub use is_available::is_available;
pub use neighbors::neighbors;
pub use qid_int::qid_int;

/// The decoded edge graph: `{ "<qid>": [<direct parent qids>] }` plus the
/// pinned-artifact version. Decoded once per process from the embedded JSON.
#[derive(serde::Deserialize)]
struct GraphFile {
    edges: HashMap<String, Vec<String>>,
    version: String,
}

/// The loaded graph, parsed once per process. `None` only if the embedded JSON
/// fails to parse (a build-time invariant — the artifact is checked in).
static GRAPH: OnceLock<Option<GraphFile>> = OnceLock::new();

/// Per-qid closure memo, guarded by a `Mutex`: the closure of a distinct qid
/// is computed at most once per process.
static MEMO: OnceLock<Mutex<HashMap<String, Vec<String>>>> = OnceLock::new();

fn graph() -> Option<&'static GraphFile> {
    GRAPH
        .get_or_init(|| {
            // Embed the pinned edge graph at compile time. Path is relative to
            // this source file (matches `fdc_runtime.rs`'s artifact paths).
            const EDGES_JSON: &[u8] =
                include_bytes!("../../Sources/LatticeLib/Resources/QIDClosureEdges.json");
            serde_json::from_slice::<GraphFile>(EDGES_JSON).ok()
        })
        .as_ref()
}

fn memo() -> &'static Mutex<HashMap<String, Vec<String>>> {
    MEMO.get_or_init(|| Mutex::new(HashMap::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_qid_returns_empty() {
        assert!(ancestors("").is_empty());
    }

    #[test]
    fn unknown_qid_returns_empty() {
        // A Q-ID absent from the pinned graph has no ancestors.
        assert!(ancestors("Q999999999").is_empty());
    }

    #[test]
    fn neighbors_both_directions_excluding_self() {
        // Pinned artifact: Q1's only direct parent is Q36906466 — so Q1's
        // neighbor set contains it, and Q36906466's neighbor set contains
        // Q1 back (the reverse child edge).
        let q1 = neighbors("Q1");
        assert!(q1.contains("Q36906466"));
        assert!(!q1.contains("Q1"));
        let parent = neighbors("Q36906466");
        assert!(parent.contains("Q1"));
        assert!(!parent.contains("Q36906466"));
    }

    #[test]
    fn neighbors_empty_unknown_is_empty() {
        assert!(neighbors("").is_empty());
        assert!(neighbors("Q999999999").is_empty());
    }

    #[test]
    fn qid_excluded_from_own_closure() {
        // The queried qid must never appear in its own ancestor closure.
        let anc = ancestors("Q146");
        assert!(!anc.contains(&"Q146".to_string()));
    }

    #[test]
    fn closure_is_numerically_sorted() {
        let anc = ancestors("Q146");
        if anc.len() < 2 {
            return; // artifact unavailable or trivial closure
        }
        for w in anc.windows(2) {
            assert!(
                qid_int(&w[0]) <= qid_int(&w[1]),
                "closure not numerically sorted: {} then {}",
                w[0],
                w[1]
            );
        }
    }

    #[test]
    fn memoized_call_is_stable() {
        // Two calls for the same qid produce identical results.
        let a = ancestors("Q5");
        let b = ancestors("Q5");
        assert_eq!(a, b);
    }

    #[test]
    fn qid_int_parses_trailing_integer() {
        assert_eq!(qid_int("Q146"), 146);
        assert_eq!(qid_int("Q1084"), 1084);
        assert_eq!(qid_int("Q5"), 5);
    }

    #[test]
    fn root_has_empty_closure() {
        // Q104709533 is present in the pinned graph with no direct parents.
        if !is_available() {
            return;
        }
        assert!(ancestors("Q104709533").is_empty());
    }

    // --- Golden cross-port pins ---
    //
    // These pin the EXACT representation DrawerFingerprint hashes: the
    // sorted-numeric "|"-joined closure, folded with the substrate FNV-1a hash16.
    // The 518/28752 and 508/17946 values are shared with the other port, so
    // they must match its closure and qidClosureHash representation.

    /// FNV-1a hash16, re-derived locally so the test does not take a
    /// substrate-types dev-dependency. Matches `substrate_types::fnv::hash16`.
    fn fnv_hash16(s: &str) -> u16 {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for b in s.bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x100_0000_01B3);
        }
        h as u16
    }

    #[test]
    fn q146_golden_pin() {
        if !is_available() {
            return;
        }
        let anc = ancestors("Q146");
        assert_eq!(anc.len(), 518);
        assert_eq!(anc.first().map(String::as_str), Some("Q336"));
        assert_eq!(fnv_hash16(&anc.join("|")), 28752);
    }

    #[test]
    fn q5_golden_pin() {
        if !is_available() {
            return;
        }
        let anc = ancestors("Q5");
        assert_eq!(anc.len(), 508);
        assert_eq!(fnv_hash16(&anc.join("|")), 17946);
    }

    #[test]
    fn distinct_closures_distinct_hashes() {
        if !is_available() {
            return;
        }
        let h146 = fnv_hash16(&ancestors("Q146").join("|"));
        let h5 = fnv_hash16(&ancestors("Q5").join("|"));
        assert_ne!(h146, h5);
    }
}
