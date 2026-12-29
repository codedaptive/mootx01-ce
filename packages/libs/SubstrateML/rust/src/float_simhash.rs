// FloatSimHash: float-input SimHash for external embedding providers.
//
// Algorithm:
//   - Generate 256 random hyperplanes from a deterministic seed.
//   - For each bit k in 0..256: output_bit_k = sign(<v, h_k>).
//   - Pack into four u64 blocks per Fingerprint256.
//
// The hyperplane generation is seeded (SplitMix64) so the same
// seed always produces the same projection across runs and
// across processes; output is bit-identical for a given (vector, seed).
//
// Two entry points share that output: `project` for one vector and
// `project_batch` for many. `project_batch` returns, for each position, the
// bits `project` returns for that vector, so a caller may batch or not without
// changing any stored fingerprint.

mod cached_planes;
mod dispatch_kernel;
mod plane_cache_limit;
mod planes;
mod project;
mod project_batch;

pub use planes::planes;
pub use project::project;
pub use project_batch::project_batch;

#[cfg(test)]
use substrate_types::fingerprint256::Fingerprint256;

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(fp: Fingerprint256) -> String {
        format!("{:016x}_{:016x}_{:016x}_{:016x}", fp.block0, fp.block1, fp.block2, fp.block3)
    }

    #[test]
    fn pinned_hex_vectors() {
        // Small integers keep every ±1 dot product exact in f32, avoiding rounding-dependent bits.
        // The pinned outputs come from the Swift port and check parity.
        let a: Vec<f32> = (0..384).map(|i| ((i * 7 + 3) % 11) as f32 - 5.0).collect();
        let b: Vec<f32> = (0..7).map(|i| ((i * 7 + 3) % 11) as f32 - 5.0).collect();
        assert_eq!(hex(project(&a, 0xDEAD_BEEF)), "dcfeb9e2f19f78df_3946b2b0518558e0_4efe03c6773f7f60_2d10ed3979422d99");
        assert_eq!(hex(project(&b, 0x42)), "4e0fa6402544e1fc_94efb685a0323c7b_4ea784b5ad7c612f_5ec10b312d558f68");
    }

    #[test]
    fn deterministic() {
        let v: Vec<f32> = (0..384).map(|i| (i as f32) / 384.0 - 0.5).collect();
        let fp1 = project(&v, 0xDEAD_BEEF);
        let fp2 = project(&v, 0xDEAD_BEEF);
        assert_eq!(fp1, fp2, "same input + seed must produce same fingerprint");
    }

    #[test]
    fn seed_affects_output() {
        let v: Vec<f32> = (0..384).map(|i| (i as f32) / 384.0 - 0.5).collect();
        let fp1 = project(&v, 0x01);
        let fp2 = project(&v, 0x02);
        assert_ne!(fp1, fp2, "different seeds should produce different fingerprints");
    }

    #[test]
    fn empty_vector_returns_zero() {
        let fp = project(&[], 0x42);
        assert_eq!(fp, Fingerprint256::ZERO);
    }

    fn hamming(a: Fingerprint256, b: Fingerprint256) -> u32 {
        (a.block0 ^ b.block0).count_ones()
            + (a.block1 ^ b.block1).count_ones()
            + (a.block2 ^ b.block2).count_ones()
            + (a.block3 ^ b.block3).count_ones()
    }

    #[test]
    fn similar_vectors_close() {
        // Fixed inputs (no rand crate); two vectors that differ
        // only slightly should produce fingerprints with low
        // Hamming distance.
        let base: Vec<f32> = (0..384).map(|i| ((i * 17 + 3) % 200) as f32 / 100.0 - 1.0).collect();
        let mut perturbed = base.clone();
        for x in perturbed.iter_mut().take(10) {
            *x += 0.01;
        }
        let fp1 = project(&base, 0xCAFE);
        let fp2 = project(&perturbed, 0xCAFE);
        let d = hamming(fp1, fp2);
        assert!(d < 32, "small perturbation should preserve most bits; got {}", d);
    }

    #[test]
    fn orthogonal_vectors_far_apart() {
        // Two deterministically-generated different vectors should
        // differ on roughly half the bits (~128 of 256).
        let v1: Vec<f32> = (0..384).map(|i| ((i * 13 + 7) % 200) as f32 / 100.0 - 1.0).collect();
        let v2: Vec<f32> = (0..384).map(|i| ((i * 29 + 11) % 200) as f32 / 100.0 - 1.0).collect();
        let fp1 = project(&v1, 0xABCD);
        let fp2 = project(&v2, 0xABCD);
        let d = hamming(fp1, fp2);
        assert!(d > 80, "random vectors should have meaningful Hamming separation; got {}", d);
        assert!(d < 180, "random vectors shouldn't be near-inverse; got {}", d);
    }
}
