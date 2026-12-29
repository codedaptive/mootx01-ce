use super::Session;
use crate::{Engram, Match};
use substrate_kernel::kernel::PortableKernel;

impl Session {
    /// Create a session with a kernel selected for the current platform.
    pub fn new() -> Self {
        Self { k: PortableKernel::for_current_platform() }
    }

    /// Hamming distance between `a` and `b`, using this session's kernel.
    pub fn distance(&self, a: &Engram, b: &Engram) -> u32 {
        self.k.hamming_distance_256(a, b)
    }

    /// Hamming distance from `probe` to each candidate, in candidate
    /// order; empty when `candidates` is empty.
    pub fn distances(&self, probe: &Engram, candidates: &[Engram]) -> Vec<u32> {
        if candidates.is_empty() {
            return Vec::new();
        }
        let mut out = vec![0u32; candidates.len()];
        self.k.hamming_distance_batch(probe, candidates, &mut out);
        out
    }

    /// The `k` nearest candidates by Hamming distance, sorted by distance
    /// then index; empty when `k == 0` or `candidates` is empty.
    pub fn find_nearest(&self,
                        probe: &Engram,
                        candidates: &[Engram],
                        k: usize) -> Vec<Match> {
        if k == 0 || candidates.is_empty() {
            return Vec::new();
        }
        // No more than `candidates.len()` matches can exist, so ask the kernel for at most that many.
        let raw = self.k.hamming_top_k(probe, candidates, k.min(candidates.len()));
        raw.into_iter()
            .map(|(idx, dist)| Match { index: idx, distance: dist })
            .collect()
    }

    /// Candidates at Hamming distance at most `max_distance` from `probe`
    /// (inclusive), sorted by distance then index.
    pub fn find_within(&self,
                       probe: &Engram,
                       candidates: &[Engram],
                       max_distance: u32) -> Vec<Match> {
        if candidates.is_empty() {
            return Vec::new();
        }
        let ds = self.distances(probe, candidates);
        let mut hits: Vec<Match> = ds.iter()
            .enumerate()
            .filter(|(_, d)| **d <= max_distance)
            .map(|(i, d)| Match { index: i, distance: *d })
            .collect();
        hits.sort();
        hits
    }

    /// Bitwise OR-reduction of `engrams` using this session's kernel; the
    /// zero engram for an empty slice.
    pub fn union(&self, engrams: &[Engram]) -> Engram {
        self.k.or_reduce_256(engrams)
    }
}
