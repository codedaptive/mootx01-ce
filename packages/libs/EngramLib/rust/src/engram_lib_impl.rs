use crate::{Engram, EngramLib, Match, Session};
use substrate_kernel::kernel::{PortableKernel, SubstrateKernel};

impl EngramLib {
    // ----- Distance -----

    /// Hamming distance between two engrams. Range: 0..=256.
    pub fn distance(a: &Engram, b: &Engram) -> u32 {
        kernel().hamming_distance_256(a, b)
    }

    /// Jaccard similarity of `probe` against each candidate, in candidate
    /// order. Set arithmetic is delegated to `substrate_types::jaccard`;
    /// an empty `candidates` gives an empty vector.
    pub fn jaccard_similarities(probe: &Engram, candidates: &[Engram]) -> Vec<f64> {
        candidates
            .iter()
            .map(|c| substrate_types::jaccard::similarity(probe, c))
            .collect()
    }

    /// Hamming distance from probe to every candidate. Returns a
    /// vector with the same length and indexing as `candidates`.
    /// Returns an empty vector if `candidates` is empty.
    pub fn distances(probe: &Engram, candidates: &[Engram]) -> Vec<u32> {
        if candidates.is_empty() {
            return Vec::new();
        }
        let mut out = vec![0u32; candidates.len()];
        kernel().hamming_distance_batch(probe, candidates, &mut out);
        out
    }

    // ----- Nearest neighbor -----

    /// The `k` nearest candidates to `probe` by Hamming distance,
    /// sorted by distance ascending, ties by candidate index ascending.
    /// Returns `min(k, candidates.len())` matches; an empty vector when
    /// `candidates` is empty or `k == 0`.
    pub fn find_nearest(probe: &Engram,
                        candidates: &[Engram],
                        k: usize) -> Vec<Match> {
        if k == 0 || candidates.is_empty() {
            return Vec::new();
        }
        // No more than `candidates.len()` matches can exist, so ask the kernel for at most that many.
        let raw = kernel().hamming_top_k(probe, candidates, k.min(candidates.len()));
        raw.into_iter()
            .map(|(idx, dist)| Match { index: idx, distance: dist })
            .collect()
    }

    /// Find the single nearest candidate. Returns `None` for an
    /// empty candidate set.
    pub fn find_nearest_one(probe: &Engram,
                            candidates: &[Engram]) -> Option<Match> {
        Self::find_nearest(probe, candidates, 1).into_iter().next()
    }

    // ----- Filtering -----

    /// Candidates at Hamming distance at most `max_distance` from
    /// `probe` (inclusive), sorted by distance ascending, ties by index.
    pub fn find_within(probe: &Engram,
                       candidates: &[Engram],
                       max_distance: u32) -> Vec<Match> {
        if candidates.is_empty() {
            return Vec::new();
        }
        let ds = Self::distances(probe, candidates);
        let mut hits: Vec<Match> = ds.iter()
            .enumerate()
            .filter(|(_, d)| **d <= max_distance)
            .map(|(i, d)| Match { index: i, distance: *d })
            .collect();
        hits.sort();
        hits
    }

    // ----- Aggregation -----

    /// Bitwise OR-reduction across a set of engrams. Returns the
    /// substrate's canonical zero engram for an empty input.
    pub fn union(engrams: &[Engram]) -> Engram {
        kernel().or_reduce_256(engrams)
    }

    /// Pairwise OR of two engrams, blockwise. Delegates to the substrate's
    /// `Fingerprint256::zip4`, the same combinator its Jaccard union uses.
    pub fn union_pair(a: &Engram, b: &Engram) -> Engram {
        a.zip4(b, |x, y| x | y)
    }

    // ----- Session -----

    /// Create a session that holds one kernel instance, so a hot loop avoids
    /// selection on kernel-backed static calls; returns the same
    /// results as the static functions.
    pub fn session() -> Session {
        Session::new()
    }
}

#[inline]
fn kernel() -> Box<dyn SubstrateKernel> {
    PortableKernel::for_current_platform()
}
