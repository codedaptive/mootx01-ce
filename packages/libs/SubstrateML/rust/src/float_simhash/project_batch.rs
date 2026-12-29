// float_simhash/project_batch.rs
//
// `project_batch`: Project a batch of float vectors to Fingerprint256 values, one per input.

use std::collections::BTreeMap;

use substrate_types::fingerprint256::Fingerprint256;

use super::cached_planes::cached_planes;
use super::dispatch_kernel::dispatch_kernel;
use super::project;

/// Project a batch of float vectors to Fingerprint256 values, one per input.
///
/// Result `i` equals `project(vectors[i], seed)` bit for bit, and the result
/// has the same length as `vectors`. Vectors may mix dimensions freely. An
/// empty slice projects to `Fingerprint256::ZERO` without reaching the kernel,
/// exactly as `project` does. No input that `project` accepts makes this panic.
///
/// Routing:
///   - Zero or one vector: the single-vector path, `project` mapped over the
///     input. SUBSTRATEKERNEL_SPEC § 5.4 keeps a batch of one on the
///     single-vector scalar op, so a one-element batch makes no batch call.
///   - Two or more vectors: the non-empty members are grouped by dimension in a
///     `BTreeMap` keyed by length, so the group order is fixed and does not
///     depend on hashing. Each group is one call to the kernel's batch op with
///     the plane set for (`seed`, group dimension); its outputs are scattered
///     back to the member indices. The kernel batch op asserts that every
///     vector matches the dimension of the plane set it is given, which is why
///     the grouping is per dimension and not one call for the whole batch.
///
/// Which kernel runs the batch op: `dispatch_kernel()`. This crate depends on
/// SubstrateKernel without the `simd-nightly` feature and does not forward it,
/// so the dispatch kernel is `ScalarKernel` here and the batch op is the trait
/// default, a loop over the single-vector op. The vectorized batch override
/// exists only in a `simd-nightly` build of SubstrateKernel. Cargo unifies
/// features across one build, so another crate in the same build (the
/// speedtest bench does) can enable `substrate-kernel/simd-nightly`; on aarch64
/// the dispatch kernel is then `SimdKernel` for this crate too. This crate
/// neither enables nor forwards the feature itself. The bits are the same on
/// either kernel.
pub fn project_batch(vectors: &[&[f32]], seed: u64) -> Vec<Fingerprint256> {
    if vectors.len() <= 1 {
        return vectors.iter().map(|&v| project(v, seed)).collect();
    }
    // Every slot starts as ZERO. Empty members are never grouped below, so they
    // keep this value, which is what `project` returns for an empty slice.
    let mut out = vec![Fingerprint256::ZERO; vectors.len()];
    let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (index, vector) in vectors.iter().enumerate() {
        if !vector.is_empty() {
            groups.entry(vector.len()).or_default().push(index);
        }
    }
    for (&dim, indices) in &groups {
        let members: Vec<&[f32]> = indices.iter().map(|&i| vectors[i]).collect();
        // The plane set is a pure function of (seed, dim), so the cached copy
        // gives the same bits that `project` gets for a member of this group.
        let planes = cached_planes(seed, dim);
        let mut group_out = vec![Fingerprint256::ZERO; members.len()];
        dispatch_kernel().float_simhash_project_batch(&members, &planes, &mut group_out);
        for (&index, fingerprint) in indices.iter().zip(group_out) {
            out[index] = fingerprint;
        }
    }
    out
}
