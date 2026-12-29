// codechi:test rit
// avx512_hamming_conformance.rs
//
// Conformance tests for the AVX-512 VPOPCNTQ Hamming-NN backend.
// See `kernel_avx512.rs` for the algorithm and the selection rule.
//
// Test structure
// ──────────────
// § Dispatcher tests (all platforms):
//   `avx512_kind_only_when_hamming_path_is_live` requires Avx512 only on
//   x86_64 with avx512f + avx512vpopcntdq, and Scalar elsewhere.
//   `for_current_platform()` never auto-selects Avx512.
//
// § Canonical-vector comparison (all platforms):
//   `of_kind_avx512_canonical_vectors_scalar_identical_on_this_host` runs the
//   canonical sweep through `of_kind(KernelKind::Avx512)` on every host. It
//   compares the VPOPCNTQ path to scalar on capable x86_64 hosts, and scalar
//   to scalar elsewhere. It does not test the struct's guarded scalar path.
//
// § Hardware conformance (ignored by default):
//   `avx512_vpopcntdq_conformance_on_canonical_vectors` asserts that the
//   feature is detected, then checks the same sweep on the VPOPCNTQ path. It
//   fails on a host without the feature. Run it on an AVX-512 VPOPCNTDQ host
//   with `--ignored`.
//
// § Direct kernel tests (x86_64 only):
//   Construct `Avx512HammingKernel` directly, including for the CPUID guard
//   test. They check the struct's guarded scalar path without VPOPCNTDQ,
//   and its vector path with the feature. Single-pair, batch and top-K
//   results must match scalar. These tests do not compile on aarch64;
//   the dispatcher, canonical comparison and ignored hardware test do.

use substrate_kernel::{KernelKind, PortableKernel};
use substrate_types::fingerprint256::Fingerprint256;

// ── § Shared fixtures ───────────────────────────────────────────────

/// Canonical probe and 256 candidates, generated from the seed
/// 0xCAFEBABEDEADBEEF (cookbook § 18.1) with an xorshift PRNG. No external
/// deps; matches the seed used in kernel/tests.rs conformance tests. Every call
/// returns the same values.
fn canonical_probe_and_candidates() -> (Fingerprint256, Vec<Fingerprint256>) {
    let mut state: u64 = 0xCAFEBABEDEADBEEF;
    let mut next = || -> u64 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let probe = Fingerprint256::new(next(), next(), next(), next());
    let candidates: Vec<Fingerprint256> = (0..256)
        .map(|_| Fingerprint256::new(next(), next(), next(), next()))
        .collect();
    (probe, candidates)
}

/// Whether this host has the AVX-512 extensions the VPOPCNTQ path needs
/// (avx512f and avx512vpopcntdq). Always false off x86_64.
fn host_has_avx512_vpopcntdq() -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        substrate_kernel::kernel_avx512::Avx512HammingKernel::has_avx512_vpopcntdq()
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        false
    }
}

// ── § Dispatcher tests — run on all platforms ───────────────────────

/// `PortableKernel::for_current_platform()` must never auto-select
/// `KernelKind::Avx512`. AVX-512 is selected only by an explicit
/// `of_kind(KernelKind::Avx512)` request.
#[test]
fn for_current_platform_never_selects_avx512() {
    // Takes the shared telemetry lock: for_current_platform() emits backend_selected into
    // the Intellectus sink that kernel_telemetry_tests counts, so an unlocked call could
    // land inside another test's sample window.
    let _guard = crate::serial::global_lock();
    let k = PortableKernel::for_current_platform();
    assert_ne!(k.kind(), KernelKind::Avx512,
        "for_current_platform() must not auto-select Avx512; AVX-512 is \
         selected only by an explicit of_kind(KernelKind::Avx512) request. \
         Got: {:?}", k.kind());
}

/// The explicit selector reports `Avx512` only when the AVX-512 Hamming
/// path is live: x86_64 with avx512f + avx512vpopcntdq. Every other host
/// receives `ScalarKernel`. Swift twin: `avx512KindOnlyWhenHammingPathIsLive`.
#[test]
fn avx512_kind_only_when_hamming_path_is_live() {
    let k = PortableKernel::of_kind(KernelKind::Avx512);
    #[cfg(target_arch = "x86_64")]
    let expected = if substrate_kernel::kernel_avx512::Avx512HammingKernel::has_avx512_vpopcntdq() {
        KernelKind::Avx512
    } else {
        KernelKind::Scalar
    };
    #[cfg(not(target_arch = "x86_64"))]
    let expected = KernelKind::Scalar;
    assert_eq!(k.kind(), expected,
        "of_kind(Avx512) must report Avx512 only when the Hamming path is live");
}

/// `of_kind(Avx512)` must produce output bit-identical to `ScalarKernel`.
/// On x86_64 with avx512f + avx512vpopcntdq this exercises VPOPCNTQ;
/// on every other host it compares ScalarKernel to ScalarKernel.
/// The direct x86_64 tests cover the struct's CPUID-guarded scalar path.
#[test]
fn of_kind_avx512_produces_scalar_identical_output() {
    let scalar   = PortableKernel::of_kind(KernelKind::Scalar);
    let avx_kind = PortableKernel::of_kind(KernelKind::Avx512);

    let probe = Fingerprint256::new(0xCAFEBABEDEADBEEF, 0x0123456789ABCDEF,
                                    0xFEDCBA9876543210, 0x1122334455667788);
    let candidates: Vec<Fingerprint256> = (0u64..16).map(|i| {
        Fingerprint256::new(
            i.wrapping_mul(0xCAFEBABEDEADBEEF),
            i.wrapping_mul(0x0123456789ABCDEF),
            i.wrapping_mul(0xFEDCBA9876543210),
            i.wrapping_mul(0x1122334455667788),
        )
    }).collect();

    let k = 5;
    let scalar_result = scalar.hamming_top_k(&probe, &candidates, k);
    let avx_result    = avx_kind.hamming_top_k(&probe, &candidates, k);

    assert_eq!(scalar_result, avx_result,
        "of_kind(Avx512).hamming_top_k diverged from ScalarKernel \
         on canonical vectors; scalar={:?} avx={:?}", scalar_result, avx_result);
}

/// `of_kind(Avx512)` is scalar-identical on the canonical sweep: 256
/// candidates, `hamming_distance_batch`, and `hamming_top_k` for k in
/// 1, 5, 10, 50. Runs on every host: it compares VPOPCNTQ to scalar with
/// avx512f + avx512vpopcntdq, and ScalarKernel to ScalarKernel without them.
/// Direct construction tests cover the struct's guarded scalar path; the
/// ignored hardware test requires the VPOPCNTQ path.
#[test]
fn of_kind_avx512_canonical_vectors_scalar_identical_on_this_host() {
    let (probe, candidates) = canonical_probe_and_candidates();
    let scalar = PortableKernel::of_kind(KernelKind::Scalar);
    let avx    = PortableKernel::of_kind(KernelKind::Avx512);

    let mut scalar_distances = vec![0u32; candidates.len()];
    let mut avx_distances    = vec![0u32; candidates.len()];
    scalar.hamming_distance_batch(&probe, &candidates, &mut scalar_distances);
    avx.hamming_distance_batch(&probe, &candidates, &mut avx_distances);
    assert_eq!(avx_distances, scalar_distances,
        "of_kind(Avx512).hamming_distance_batch diverged from ScalarKernel \
         on the canonical sweep");

    for k in [1usize, 5, 10, 50] {
        let scalar_topk = scalar.hamming_top_k(&probe, &candidates, k);
        let avx_topk    = avx.hamming_top_k(&probe, &candidates, k);
        assert_eq!(avx_topk, scalar_topk,
            "of_kind(Avx512).hamming_top_k diverged from ScalarKernel at k={}: \
             scalar={:?} avx={:?}", k, scalar_topk, avx_topk);
    }
}

// ── § Hardware conformance — ignored by default ─────────────────────

/// Canonical-vector conformance for the AVX-512 VPOPCNTQ fast path.
///
/// Ignored by default because it needs an AVX-512 VPOPCNTDQ host. Run it
/// there with `--ignored`. The test asserts that the feature is detected, so
/// on any other host it fails instead of passing without checking the fast
/// path. With the feature present, `of_kind(Avx512)` must return the AVX-512
/// kernel and match `ScalarKernel` on the canonical sweep: distances and
/// top-K, with no tolerance.
#[test]
#[ignore = "requires AVX-512 VPOPCNTDQ host; run with --ignored"]
fn avx512_vpopcntdq_conformance_on_canonical_vectors() {
    assert!(host_has_avx512_vpopcntdq(),
        "avx512f + avx512vpopcntdq not detected on this host ({}). This ignored \
         test checks the VPOPCNTQ path and cannot pass without it. Run it only \
         on an AVX-512 VPOPCNTDQ x86_64 host.", std::env::consts::ARCH);

    let (probe, candidates) = canonical_probe_and_candidates();
    let scalar = PortableKernel::of_kind(KernelKind::Scalar);
    let avx    = PortableKernel::of_kind(KernelKind::Avx512);
    assert_eq!(avx.kind(), KernelKind::Avx512,
        "of_kind(Avx512) must return the AVX-512 kernel on this host; got {:?}",
        avx.kind());

    let mut scalar_distances = vec![0u32; candidates.len()];
    let mut avx_distances    = vec![0u32; candidates.len()];
    scalar.hamming_distance_batch(&probe, &candidates, &mut scalar_distances);
    avx.hamming_distance_batch(&probe, &candidates, &mut avx_distances);
    for (i, (&scalar_d, &avx_d)) in scalar_distances.iter()
        .zip(avx_distances.iter())
        .enumerate()
    {
        assert_eq!(scalar_d, avx_d,
            "AVX-512 VPOPCNTQ diverged from scalar reference at \
             candidate index {} (scalar={} avx512={})", i, scalar_d, avx_d);
    }

    for k in [1usize, 5, 10, 50] {
        let scalar_topk = scalar.hamming_top_k(&probe, &candidates, k);
        let avx_topk    = avx.hamming_top_k(&probe, &candidates, k);
        assert_eq!(scalar_topk, avx_topk,
            "AVX-512 hamming_top_k diverged from scalar at k={}: \
             scalar={:?} avx512={:?}", k, scalar_topk, avx_topk);
    }
}

// ── § Direct kernel tests — x86_64 only ─────────────────────────────
//
// These tests construct `Avx512HammingKernel` and call its methods. The
// VPOPCNTQ path runs inside those methods only after CPUID confirms the
// features. They do not exist on aarch64 (the whole cfg block is absent).

#[cfg(target_arch = "x86_64")]
mod avx512_x86_only {
    use super::*;
    use substrate_kernel::kernel_avx512::Avx512HammingKernel;
    use substrate_kernel::kernel::ScalarKernel;
    use substrate_kernel::kernel::SubstrateKernel;

    /// Direct construction reaches the kernel's CPUID guards even when
    /// `of_kind(Avx512)` would return `ScalarKernel`. On x86_64 without
    /// avx512f + avx512vpopcntdq, batch and top-K must complete without
    /// SIGILL and match scalar. With both features, the VPOPCNTQ path
    /// must produce the same exact integer distances and ranking.
    ///
    /// Uses 20 candidates: two full groups of eight plus a four-element
    /// scalar tail on the vector path, from seed 0xCAFEBABEDEADBEEF.
    #[test]
    fn cpuid_guard_prevents_intrinsics_without_feature() {
        let scalar = ScalarKernel::new();
        let avx_kernel = Avx512HammingKernel::new();

        // Two vector groups plus a tail exercise both batch paths on capable hosts.
        let mut state: u64 = 0xCAFEBABEDEADBEEF;
        let mut next = || -> u64 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let probe = Fingerprint256::new(next(), next(), next(), next());
        let candidates: Vec<Fingerprint256> = (0..20)
            .map(|_| Fingerprint256::new(next(), next(), next(), next()))
            .collect();

        // An unguarded intrinsic would SIGILL on unsupported x86_64 hardware.
        let mut scalar_out = vec![0u32; candidates.len()];
        let mut avx_out = vec![0u32; candidates.len()];
        scalar.hamming_distance_batch(&probe, &candidates, &mut scalar_out);
        avx_kernel.hamming_distance_batch(&probe, &candidates, &mut avx_out);
        assert_eq!(scalar_out, avx_out,
            "Avx512HammingKernel::hamming_distance_batch must be scalar-identical \
             and safe with or without avx512f + avx512vpopcntdq");

        let k = 5;
        let scalar_topk = scalar.hamming_top_k(&probe, &candidates, k);
        let avx_topk = avx_kernel.hamming_top_k(&probe, &candidates, k);
        assert_eq!(scalar_topk, avx_topk,
            "Avx512HammingKernel::hamming_top_k must be scalar-identical \
             and safe with or without avx512f + avx512vpopcntdq");
    }

    #[test]
    fn avx512_hamming_top_k_huge_k_returns_all_candidates() {
        let candidates = [
            Fingerprint256::new(0b111, 0, 0, 0),
            Fingerprint256::new(0, 1, 0, 0),
            Fingerprint256::new(0, 0, 0b1111, 0),
            Fingerprint256::new(0, 0, 0, 0b11),
        ];
        let kernel = Avx512HammingKernel::new();
        assert_eq!(kernel.hamming_top_k(&Fingerprint256::ZERO, &candidates, usize::MAX),
                   vec![(1, 1), (3, 2), (0, 3), (2, 4)]);
    }

    /// Single-pair conformance via the explicit `Avx512HammingKernel` struct.
    /// On hosts without VPOPCNTDQ: exercises the scalar fallback path
    /// inside the kernel (still bit-identical). Passes on all x86_64 hosts.
    #[test]
    fn avx512_single_pair_matches_scalar() {
        let scalar = ScalarKernel::new();
        let avx    = Avx512HammingKernel::new();
        let pairs = [
            // Pair built from the canonical constants
            (
                Fingerprint256::new(0xCAFEBABEDEADBEEF, 0x0123456789ABCDEF,
                                    0xFEDCBA9876543210, 0x1122334455667788),
                Fingerprint256::new(0x8877665544332211, 0xFEDCBA9876543210,
                                    0x0123456789ABCDEF, 0xCAFEBABEDEADBEEF),
            ),
            // All-ones vs all-zeros: distance must be 256
            (
                Fingerprint256::new(u64::MAX, u64::MAX, u64::MAX, u64::MAX),
                Fingerprint256::ZERO,
            ),
            // Identity: distance must be 0
            (Fingerprint256::ZERO, Fingerprint256::ZERO),
        ];
        for (a, b) in &pairs {
            assert_eq!(avx.hamming_distance_256(a, b),
                       scalar.hamming_distance_256(a, b),
                "Avx512HammingKernel::hamming_distance_256 diverged from \
                 scalar for pair ({:?}, {:?})", a, b);
        }
    }
}
