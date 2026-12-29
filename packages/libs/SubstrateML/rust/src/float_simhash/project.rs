// float_simhash/project.rs
//
// `project`: Project a float vector to a 256-bit Fingerprint256 via signed hyperplane projection.

use substrate_types::fingerprint256::Fingerprint256;

use super::cached_planes::cached_planes;
use super::dispatch_kernel::dispatch_kernel;

/// Project a float vector to a 256-bit Fingerprint256 via
/// signed hyperplane projection.
///
/// Parameters:
///   `vector`: dense input vector (any dimension; 384 for
///     MiniLM, 768 for BERT base, 768 for EmbeddingGemma 300M).
///   `seed`: deterministic seed for hyperplane generation. Same
///     seed always produces the same projection. Different
///     providers should use different seeds so their fingerprints
///     are model-tagged independent of vector content.
pub fn project(vector: &[f32], seed: u64) -> Fingerprint256 {
    if vector.is_empty() {
        return Fingerprint256::ZERO;
    }
    // Single canonical leaf: project routes through the SubstrateKernel dispatch
    // op (SUBSTRATEKERNEL_SPEC § 5.4) rather than an inline loop. `planes`
    // materializes the ±1 hyperplane set; the kernel applies it (pure
    // signed-sum-and-sign). The platform kernel is selected once and cached — the
    // projection is on the hot encode path, so re-selecting per call would re-run
    // backend detection. Backend choice is made inside the kernel, so this call
    // site does not change with it.
    let p = cached_planes(seed, vector.len());
    dispatch_kernel().float_simhash_project(vector, &p)
}
