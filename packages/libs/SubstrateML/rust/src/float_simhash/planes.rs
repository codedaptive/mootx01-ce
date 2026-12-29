// float_simhash/planes.rs
//
// `planes`: Materialize the ±1 hyperplane set `project` uses for `dim`, as a `FloatSimHashPlanes` for
// the SubstrateKernel dispatch op `float_simhash_project` (SUBSTRATEKERNEL_SPEC § 5.4).

use substrate_types::float_simhash_planes::FloatSimHashPlanes;

use crate::random_walks::SplitMix64;

/// Materialize the ±1 hyperplane set `project` uses for `dim`, as a
/// `FloatSimHashPlanes` for the SubstrateKernel dispatch op
/// `float_simhash_project` (SUBSTRATEKERNEL_SPEC § 5.4).
///
/// Generated in the SAME SplitMix64 draw order `project` consumes — 256
/// hyperplanes outer, `dim` coordinates inner — so the kernel op fed these
/// planes reproduces `project(vector, seed)` bit for bit. A sign bit is set
/// when the draw's low bit is 1, i.e. plane = +1. The kernel reads a set bit
/// as +1 and a clear bit as -1. Deterministic and seed-immutable;
/// callers cache it per (seed, dim).
pub fn planes(seed: u64, dim: usize) -> FloatSimHashPlanes {
    let total = 256 * dim;
    let mut words = vec![0u64; total.div_ceil(64)];
    let mut rng = SplitMix64::new(seed);
    let mut bit_index = 0usize;
    for _ in 0..256 {
        for _ in 0..dim {
            let u = rng.next();
            if (u & 1) == 1 {
                words[bit_index >> 6] |= 1u64 << (bit_index & 63);
            }
            bit_index += 1;
        }
    }
    FloatSimHashPlanes::new(dim, words)
}
