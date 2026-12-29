// reduction_composition/assembly_expand.rs
//
// The `assembly_expand` function.

use std::collections::BTreeSet;
use crate::reduction_signals::{reference_codes, ReductionCandidate};

/// SPLIT-FACT ASSEMBLY EXPANSION. For each ranked candidate carrying a
/// reference code (`REF-NNNN`), promote the FIRST not-yet-emitted partner
/// sharing that code to immediately follow it, so both halves of a split fact
/// are co-surfaced inside the bounded window. Deterministic forward scan;
/// idempotent.
pub fn assembly_expand(pool: &[ReductionCandidate]) -> Vec<ReductionCandidate> {
    let n = pool.len();
    if n <= 1 {
        return pool.to_vec();
    }
    let codes: Vec<BTreeSet<String>> = pool.iter().map(|c| reference_codes(&c.content)).collect();
    let mut emitted = vec![false; n];
    let mut out: Vec<ReductionCandidate> = Vec::with_capacity(n);

    for i in 0..n {
        if emitted[i] {
            continue;
        }
        emitted[i] = true;
        out.push(pool[i].clone());
        if codes[i].is_empty() {
            continue;
        }
        // Pull the first not-yet-emitted partner sharing any of i's codes.
        for j in 0..n {
            if emitted[j] || j == i {
                continue;
            }
            if !codes[i].is_disjoint(&codes[j]) {
                emitted[j] = true;
                out.push(pool[j].clone());
                break;
            }
        }
    }
    out
}
