// codechi:test rit
//! Float SimHash projection: canonical cross-port vectors and batch conformance.
//!
//! The Swift port checks the same table and the same batch rules; the two ports
//! must agree bit for bit.
//!
//! Inputs are generated, not stored:
//! - Planes for dimension `d`: a fresh SplitMix64 seeded `0x5EED5EED`; the
//!   sign words are the first `ceil(256 * d / 64)` outputs.
//! - Vectors for dimension `d`: a fresh SplitMix64 seeded `0xF10A7`; five
//!   vectors, vector-major. Each component is `(x >> 40) as f32 / 2^23 - 1.0`,
//!   computed in f32 (exact, because `x >> 40` has 24 bits).
//!
//! The expected fingerprints were computed independently in Python with
//! float32 rounding per operation. That generator is scratch work and is not
//! part of the repository; the table itself is the pinned reference.

use substrate_kernel::kernel::{KernelKind, PortableKernel, ScalarKernel, SubstrateKernel};
use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::float_simhash_planes::FloatSimHashPlanes;

/// Deterministic 64-bit generator used for every canonical input. Constants are
/// the standard SplitMix64 finaliser. Wrapping arithmetic is required because
/// the multiplications overflow u64 by design.
struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// One vector component in [-1.0, 1.0). The shift keeps 24 bits, which f32
    /// holds exactly, so the division by 2^23 and the subtraction are exact.
    fn next_component(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32) / 8_388_608.0_f32 - 1.0_f32
    }
}

/// Canonical hyperplanes for dimension `dim`. 256 planes of `dim` sign bits,
/// packed plane-major into `ceil(256 * dim / 64)` words.
fn canonical_planes(dim: usize) -> FloatSimHashPlanes {
    let words = (256 * dim + 63) / 64;
    let mut rng = SplitMix64::new(0x5EED_5EED);
    let sign_bits: Vec<u64> = (0..words).map(|_| rng.next_u64()).collect();
    FloatSimHashPlanes::new(dim, sign_bits)
}

/// Canonical input vectors for dimension `dim`: five vectors, vector-major.
fn canonical_vectors(dim: usize) -> Vec<Vec<f32>> {
    let mut rng = SplitMix64::new(0xF10A_7);
    (0..5)
        .map(|_| (0..dim).map(|_| rng.next_component()).collect())
        .collect()
}

/// Expected fingerprints: (dimension, vector index, [block0, block1, block2, block3]).
const EXPECTED: [(usize, usize, [u64; 4]); 20] = [
    (1, 0, [0x99a4143d34585f45, 0xfc18d87fcc9ca7a3, 0x7220ff9660d13a72, 0x64ffc8847b7f23c0]),
    (1, 1, [0x99a4143d34585f45, 0xfc18d87fcc9ca7a3, 0x7220ff9660d13a72, 0x64ffc8847b7f23c0]),
    (1, 2, [0x99a4143d34585f45, 0xfc18d87fcc9ca7a3, 0x7220ff9660d13a72, 0x64ffc8847b7f23c0]),
    (1, 3, [0x665bebc2cba7a0ba, 0x03e727803363585c, 0x8ddf00699f2ec58d, 0x9b00377b8480dc3f]),
    (1, 4, [0x665bebc2cba7a0ba, 0x03e727803363585c, 0x8ddf00699f2ec58d, 0x9b00377b8480dc3f]),
    (7, 0, [0xb83a66f96e9c5afd, 0x4cdbf7004b3fcea8, 0x0012b47078fcdc86, 0xd1fd40f9b2fa0a54]),
    (7, 1, [0xc305a9eed9186d7a, 0x3e268bc948d47363, 0x9fbbcd02030959b8, 0x928563175746308b]),
    (7, 2, [0x346dba8246efb194, 0xe1dcc437f54b3df5, 0xe36b376bb6a4a3ad, 0xc86eba22e91d5463]),
    (7, 3, [0xf9d15d793c61846a, 0x3195bc77ca0f519f, 0x1500b805dc698600, 0x7f1b9d99d92d4a9b]),
    (7, 4, [0x9ce1d3700ce7b00e, 0x834130b4da8fb099, 0x42e57ab41970b275, 0x3d62b626e82ccdfb]),
    (64, 0, [0xc8c754ee3ce33095, 0xab8e4ed9508bd759, 0xe9ba2080553fac01, 0xd378d1e349dabeb7]),
    (64, 1, [0x5f7276c516a0d7da, 0xc65cfdd3076d9bdf, 0x76345548bb21d6d6, 0xcf762e50f7a57b51]),
    (64, 2, [0xa6a2cb3b30d30236, 0x18470fb57c506fe1, 0xedbad5766a1b5821, 0xa6f5a67d0ed3d42a]),
    (64, 3, [0xe7462ac5dac9c812, 0x517fb504a63a2c97, 0x36258da52972379d, 0x2e3b2e9171c4616f]),
    (64, 4, [0x6f5916d6c17eece3, 0x8df983e0b055b89f, 0x6371c2be1db8637c, 0x753c2f30f9af2ac2]),
    (384, 0, [0x6279eb349caff629, 0x32968743199bbf27, 0x0a906f9ec1c592bd, 0x0ae151c86e89143b]),
    (384, 1, [0xae5d46c11cb9dcc7, 0xb524cee3e12c05d4, 0xd17f5671a49d6872, 0xa0cfda0b3aecfba2]),
    (384, 2, [0x2ff6e7fc32e05068, 0x7cc5359f11b74864, 0x824f8fcf34f0d667, 0x948d8e44c7ff510d]),
    (384, 3, [0xefd562b3a7310ef6, 0x353b59c06187a9df, 0xfb08540764667e71, 0xfff5961fb3387323]),
    (384, 4, [0x4555fe57f2a9f188, 0xf3f47ad78a584274, 0x4805a885e6fccc68, 0xba9da67b474bcc2e]),
];

fn fp(blocks: [u64; 4]) -> Fingerprint256 {
    Fingerprint256::new(blocks[0], blocks[1], blocks[2], blocks[3])
}

#[test]
fn generator_matches_contract_check_values() {
    // Contract check values for dimension 7: the first two plane words and the
    // first three components of vector 0. If these fail, the generator differs
    // from the Python reference and every table row below is meaningless.
    let planes = canonical_planes(7);
    assert_eq!(planes.sign_bits[0], 0x99a4_143d_3458_5f45);
    assert_eq!(planes.sign_bits[1], 0xfc18_d87f_cc9c_a7a3);
    let vectors = canonical_vectors(7);
    assert_eq!(vectors[0][0], 0.12227368354797363_f32);
    assert_eq!(vectors[0][1], 0.6055828332901001_f32);
    assert_eq!(vectors[0][2], 0.4292548894882202_f32);
}

#[test]
fn scalar_single_projection_matches_table_for_every_row() {
    let kernel = ScalarKernel::new();
    for &(dim, index, blocks) in EXPECTED.iter() {
        let planes = canonical_planes(dim);
        let vectors = canonical_vectors(dim);
        let got = kernel.float_simhash_project(&vectors[index], &planes);
        assert_eq!(
            got,
            fp(blocks),
            "ScalarKernel::float_simhash_project: dim {dim}, vector {index}"
        );
    }
}

/// Every kernel kind the dispatcher hands out on this build. With `simd-nightly`,
/// `of_kind(Simd)` is the SIMD kernel. Otherwise it is the scalar fallback,
/// so the same assertions run on both build lanes.
fn kernels_under_test() -> Vec<(&'static str, Box<dyn SubstrateKernel>)> {
    vec![
        ("scalar", PortableKernel::of_kind(KernelKind::Scalar)),
        ("simd", PortableKernel::of_kind(KernelKind::Simd)),
    ]
}

fn as_refs(vectors: &[Vec<f32>]) -> Vec<&[f32]> {
    vectors.iter().map(|v| v.as_slice()).collect()
}

/// Seeded inputs for the batch-versus-scalar comparison. Vector 0 is all +0.0 and
/// vector 1 is all -0.0. Both give every plane sum of +/-0.0, so neither can set
/// a bit under the strict `> 0` rule. Later vectors mix exact zeros and -0.0 among
/// random components.
fn adversarial_batch(dim: usize, count: usize, seed: u64) -> Vec<Vec<f32>> {
    let mut rng = SplitMix64::new(seed);
    let mut batch = Vec::with_capacity(count);
    for v in 0..count {
        let mut vector = Vec::with_capacity(dim);
        for i in 0..dim {
            let component = match v {
                0 => 0.0_f32,
                1 => -0.0_f32,
                _ => match (v + i) % 5 {
                    0 => -0.0_f32,
                    1 => 0.0_f32,
                    _ => rng.next_component(),
                },
            };
            vector.push(component);
        }
        batch.push(vector);
    }
    batch
}

#[test]
fn batch_over_canonical_vectors_matches_table_on_every_kernel() {
    for (name, kernel) in kernels_under_test() {
        for dim in [1usize, 7, 64, 384] {
            let planes = canonical_planes(dim);
            let vectors = canonical_vectors(dim);
            let refs = as_refs(&vectors);
            let mut out = vec![Fingerprint256::ZERO; refs.len()];
            kernel.float_simhash_project_batch(&refs, &planes, &mut out);
            for &(row_dim, index, blocks) in EXPECTED.iter() {
                if row_dim == dim {
                    assert_eq!(
                        out[index],
                        fp(blocks),
                        "{name}: float_simhash_project_batch dim {dim}, vector {index}"
                    );
                }
            }
        }
    }
}

#[test]
fn batch_matches_scalar_per_vector_bit_for_bit_over_sizes_and_dims() {
    // Without simd-nightly, of_kind(Simd) returns the scalar fallback, so this
    // compares scalar with scalar. With simd-nightly, batch sizes cover
    // FLOAT_SIMHASH_BATCH_CROSSOVER = 4: below it projection is per-vector scalar;
    // at and above it the vertical-SIMD path runs. Neither path chunks over
    // vectors or coordinates: f32x4 lanes cover four of the 256 hyperplanes,
    // and each vector is projected on its own. Plane rows can straddle 64-bit
    // sign words. The small dims carry every listed batch size. Dim 97 (unaligned
    // rows longer than one word) and production dim 384 run at the crossover,
    // covering slots 0-2 and a fourth vector mixing random components and zeros.
    let scalar = ScalarKernel::new();
    let simd = PortableKernel::of_kind(KernelKind::Simd);
    for (dims, counts) in [
        (&[1usize, 3, 7][..], &[0usize, 1, 2, 3, 4, 5, 8, 17][..]),
        (&[97usize, 384][..], &[4usize][..]),
    ] {
        for &dim in dims {
            let planes = canonical_planes(dim);
            for &count in counts {
                let seed = 0xB47C_4000_u64 ^ ((dim as u64) << 16) ^ (count as u64);
                let vectors = adversarial_batch(dim, count, seed);
                let refs = as_refs(&vectors);
                let expected: Vec<Fingerprint256> = vectors
                    .iter()
                    .map(|v| scalar.float_simhash_project(v, &planes))
                    .collect();
                let mut got = vec![Fingerprint256::ZERO; count];
                simd.float_simhash_project_batch(&refs, &planes, &mut got);
                assert_eq!(
                    got, expected,
                    "SIMD batch must equal ScalarKernel per-vector: dim {dim}, batch size {count}"
                );
            }
        }
    }
}

#[test]
fn batch_empty_vector_element_yields_zero_in_that_slot() {
    let planes = canonical_planes(7);
    let canonical = canonical_vectors(7);
    let empty: Vec<f32> = Vec::new();
    let refs: Vec<&[f32]> = vec![
        empty.as_slice(),
        canonical[0].as_slice(),
        empty.as_slice(),
        canonical[2].as_slice(),
    ];
    let scalar = ScalarKernel::new();
    let expected_1 = scalar.float_simhash_project(&canonical[0], &planes);
    let expected_3 = scalar.float_simhash_project(&canonical[2], &planes);
    for (name, kernel) in kernels_under_test() {
        let mut out = vec![Fingerprint256::ZERO; refs.len()];
        kernel.float_simhash_project_batch(&refs, &planes, &mut out);
        assert_eq!(out[0], Fingerprint256::ZERO, "{name}: empty slot 0 must be .zero");
        assert_eq!(out[1], expected_1, "{name}: non-empty slot 1");
        assert_eq!(out[2], Fingerprint256::ZERO, "{name}: empty slot 2 must be .zero");
        assert_eq!(out[3], expected_3, "{name}: non-empty slot 3");
    }
}

#[test]
#[should_panic(expected = "assertion `left == right` failed")]
fn batch_out_length_mismatch_panics() {
    // Contract: the batch method asserts vectors.len() == out.len() with assert_eq!,
    // so a short output buffer panics with the assert_eq! header.
    let planes = canonical_planes(7);
    let vectors = canonical_vectors(7);
    let refs = as_refs(&vectors);
    let mut out = vec![Fingerprint256::ZERO; refs.len() - 1];
    PortableKernel::of_kind(KernelKind::Scalar).float_simhash_project_batch(&refs, &planes, &mut out);
}
