// codechi:test rit
use super::*;
// Kept whole past 300 lines: a split would change the kernel::tests::* test IDs (S-540).
// ----- Dispatcher selection tests
//
// These tests assert that PortableKernel::for_current_platform()
// and PortableKernel::of_kind() return the kernel they claim
// to return. Without these tests, a misconfigured #[cfg] gate
// could silently route everything to ScalarKernel while the
// conformance gate still passes (because scalar and simd
// produce identical output). The tests fail loudly if the
// dispatcher routes wrong.

#[test]
fn of_kind_scalar_returns_scalar() {
    let k = PortableKernel::of_kind(KernelKind::Scalar);
    assert_eq!(k.kind(), KernelKind::Scalar,
               "of_kind(Scalar) must return a ScalarKernel");
}

#[test]
fn of_kind_simd_returns_simd_when_feature_enabled() {
    let k = PortableKernel::of_kind(KernelKind::Simd);
    #[cfg(feature = "simd-nightly")]
    assert_eq!(k.kind(), KernelKind::Simd,
               "with simd-nightly enabled, of_kind(Simd) must return a SimdKernel");
    #[cfg(not(feature = "simd-nightly"))]
    assert_eq!(k.kind(), KernelKind::Scalar,
               "without simd-nightly, of_kind(Simd) must fall through to ScalarKernel");
}

#[test]
fn for_current_platform_picks_simd_on_aarch64_with_feature() {
    let k = PortableKernel::for_current_platform();
    #[cfg(all(target_arch = "aarch64", feature = "simd-nightly"))]
    assert_eq!(k.kind(), KernelKind::Simd,
               "on aarch64 + simd-nightly, for_current_platform must return SimdKernel; \
                got {:?}", k.kind());
    #[cfg(not(all(target_arch = "aarch64", feature = "simd-nightly")))]
    assert_eq!(k.kind(), KernelKind::Scalar,
               "off aarch64 OR without simd-nightly, for_current_platform must return \
                ScalarKernel; got {:?}", k.kind());
}

// ----- Behavioral conformance: dispatcher's choice produces
//       byte-identical output to the scalar reference. If the
//       dispatcher silently routed wrong (e.g., a SimdKernel
//       with a buggy override), this test catches it
//       independent of the type assertion above.

#[test]
fn dispatcher_or_reduce_matches_scalar() {
    let scalar = ScalarKernel::new();
    let dispatched = PortableKernel::for_current_platform();
    let fingerprints: Vec<Fingerprint256> = (0..32u64)
        .map(|i| Fingerprint256::new(i, i.wrapping_mul(0x9E3779B97F4A7C15),
                                     i.wrapping_mul(0xBF58476D1CE4E5B9),
                                     i.wrapping_mul(0x94D049BB133111EB)))
        .collect();
    let s = scalar.or_reduce_256(&fingerprints);
    let d = dispatched.or_reduce_256(&fingerprints);
    assert_eq!(s, d,
               "dispatcher's or_reduce_256 must produce scalar-identical output; \
                scalar={:?} dispatched={:?} kind={:?}", s, d, dispatched.kind());
}

#[test]
fn count_fold_conformance_across_kernels() {
    // Every kernel kind must produce a CountVector256 identical to
    // the scalar reference. Kinds without an override inherit the
    // reference and compare trivially. SimdKernel (simd-nightly)
    // overrides count_fold_256 and is checked for real.
    let scalar = ScalarKernel::new();
    let fingerprints: Vec<Fingerprint256> = (0..257u64)
        .map(|i| Fingerprint256::new(i.wrapping_mul(0x9E3779B97F4A7C15),
                                     i.wrapping_mul(0xBF58476D1CE4E5B9),
                                     i.wrapping_mul(0x94D049BB133111EB),
                                     i.wrapping_mul(0x2545F4914F6CDD1D)))
        .collect();
    let reference = scalar.count_fold_256(&fingerprints);
    for kind in [KernelKind::Scalar, KernelKind::Simd, KernelKind::Neon,
                 KernelKind::Avx512, KernelKind::Avx2] {
        let k = PortableKernel::of_kind(kind);
        assert_eq!(k.count_fold_256(&fingerprints), reference,
                   "kernel {:?} diverged from scalar reference", kind);
    }
}

#[test]
fn dispatcher_hamming_distance_matches_scalar() {
    let scalar = ScalarKernel::new();
    let dispatched = PortableKernel::for_current_platform();
    let a = Fingerprint256::new(0xCAFEBABE, 0xDEADBEEF, 0x0123456789ABCDEF, 0xFEDCBA9876543210);
    let b = Fingerprint256::new(0x12345678, 0x9ABCDEF0, 0x0F0F0F0F0F0F0F0F, 0xF0F0F0F0F0F0F0F0);
    assert_eq!(scalar.hamming_distance_256(&a, &b),
               dispatched.hamming_distance_256(&a, &b));
}
// Tie-break tests: ties break by candidate index, ascending.

#[test]
fn hamming_top_k_ties_break_by_index_ascending() {
    let kernel = ScalarKernel::new();
    let probe = Fingerprint256::ZERO;
    let candidates = vec![
        Fingerprint256::new(0b0001, 0, 0, 0),       // idx 0, d=1
        Fingerprint256::new(0b0011, 0, 0, 0),       // idx 1, d=2 (tie)
        Fingerprint256::new(0b0111, 0, 0, 0),       // idx 2, d=3
        Fingerprint256::new(0, 0b0001, 0, 0),       // idx 3, d=1 (tie)
        Fingerprint256::new(0, 0b0011, 0, 0),       // idx 4, d=2 (tie)
        Fingerprint256::new(0b1111, 0, 0, 0),       // idx 5, d=4
        Fingerprint256::new(0, 0, 0b0001, 0),       // idx 6, d=1 (tie)
        Fingerprint256::new(0, 0, 0b0011, 0),       // idx 7, d=2 (tie)
    ];

    let top = kernel.hamming_top_k(&probe, &candidates, 5);
    assert_eq!(top.len(), 5);
    assert_eq!(top[0], (0, 1));
    assert_eq!(top[1], (3, 1));
    assert_eq!(top[2], (6, 1));
    assert_eq!(top[3], (1, 2));
    assert_eq!(top[4], (4, 2));
}

#[test]
fn hamming_top_k_equals_full_sort_prefix() {
    // Deterministic xorshift PRNG (no deps).
    let mut state: u64 = 0xCAFE_BABE_DEAD_BEEF;
    let mut next = || -> u64 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };

    let kernel = ScalarKernel::new();
    let candidates: Vec<Fingerprint256> = (0..200).map(|_| {
        Fingerprint256::new(next(), next(), next(), next())
    }).collect();
    let probe = Fingerprint256::new(0x123, 0x456, 0x789, 0xABC);

    let via_heap = kernel.hamming_top_k(&probe, &candidates, 13);

    let mut scored: Vec<(usize, u32)> = candidates.iter().enumerate()
        .map(|(idx, fp)| (idx, kernel.hamming_distance_256(&probe, fp)))
        .collect();
    scored.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
    let via_full_sort: Vec<(usize, u32)> = scored.into_iter().take(13).collect();

    assert_eq!(via_heap, via_full_sort, "heap diverged from full-sort prefix");
}

#[test]
fn hamming_top_k_k_zero_returns_empty() {
    let kernel = ScalarKernel::new();
    let probe = Fingerprint256::ZERO;
    let candidates = vec![Fingerprint256::new(1, 2, 3, 4)];
    let top = kernel.hamming_top_k(&probe, &candidates, 0);
    assert!(top.is_empty());
}

#[test]
fn hamming_top_k_k_larger_than_candidates_returns_all() {
    let kernel = ScalarKernel::new();
    let probe = Fingerprint256::ZERO;
    let candidates = vec![
        Fingerprint256::new(1, 0, 0, 0),
        Fingerprint256::new(0, 0, 0, 1),
    ];
    let top = kernel.hamming_top_k(&probe, &candidates, 10);
    assert_eq!(top.len(), 2);
}

#[test]
fn float_simhash_project_valid_dim_is_deterministic() {
    // Verifies that the dim-check guard does not perturb output for
    // valid inputs: two calls with matching planes.dim == vector.len()
    // must produce the same Fingerprint256.
    let dim = 4usize;
    let word_count = (256 * dim + 63) / 64; // 16 words
    // Alternating 0xAA/0x55 gives a deterministic mix of +1/-1 plane signs.
    let sign_bits: Vec<u64> = (0..word_count)
        .map(|i| if i % 2 == 0 { 0xAAAA_AAAA_AAAA_AAAA } else { 0x5555_5555_5555_5555 })
        .collect();
    let planes = FloatSimHashPlanes::new(dim, sign_bits);
    let vector = vec![1.0f32, -0.5, 0.25, -0.125];

    let kernel = ScalarKernel::new();
    let fp1 = kernel.float_simhash_project(&vector, &planes);
    let fp2 = kernel.float_simhash_project(&vector, &planes);
    assert_eq!(fp1, fp2, "float_simhash_project must be deterministic for valid dim inputs");
}

#[test]
#[should_panic(expected = "FloatSimHashPlanes::dim")]
fn float_simhash_project_dim_mismatch_panics() {
    // planes.dim=4 but vector.len()=3 — guard must panic.
    let dim = 4usize;
    let word_count = (256 * dim + 63) / 64;
    let sign_bits: Vec<u64> = vec![0u64; word_count];
    let planes = FloatSimHashPlanes::new(dim, sign_bits);
    let vector = vec![1.0f32, 2.0, 3.0]; // len=3, not 4

    let kernel = ScalarKernel::new();
    let _ = kernel.float_simhash_project(&vector, &planes);
}

// ----- Hamming parity vectors: zero / ones / half (NEON wrap-around)
//
// The Swift NEON kernel wraps a Hamming distance of 256 to 0 on the
// all-ones input. Rust has no NEON kernel, so these vectors pin the
// correct values on every kernel the dispatcher can return:
//   zero = all-zero Fingerprint256
//   ones = four u64::MAX words (popcount 256)
//   half = [u64::MAX, u64::MAX, 0, 0] (distance 128 from zero)

/// The scalar reference plus `of_kind(k)` for every `KernelKind`.
/// `of_kind(Simd)` is SimdKernel only with `simd-nightly`; otherwise scalar.
/// `of_kind(Avx512)` is scalar unless x86_64 has avx512f + avx512vpopcntdq.
fn parity_kernels() -> Vec<(String, Box<dyn SubstrateKernel>)> {
    let mut kernels: Vec<(String, Box<dyn SubstrateKernel>)> =
        vec![("ScalarKernel".to_string(), Box::new(ScalarKernel::new()))];
    for kind in [KernelKind::Scalar, KernelKind::Simd, KernelKind::Neon,
                 KernelKind::Avx512, KernelKind::Avx2] {
        kernels.push((format!("of_kind({:?})", kind), PortableKernel::of_kind(kind)));
    }
    kernels
}

fn parity_zero() -> Fingerprint256 { Fingerprint256::new(0, 0, 0, 0) }
fn parity_ones() -> Fingerprint256 {
    Fingerprint256::new(u64::MAX, u64::MAX, u64::MAX, u64::MAX)
}
fn parity_half() -> Fingerprint256 { Fingerprint256::new(u64::MAX, u64::MAX, 0, 0) }

#[test]
fn hamming_distance_256_zero_vs_ones_is_256_on_every_kernel() {
    let zero = parity_zero();
    let ones = parity_ones();
    for (name, k) in parity_kernels() {
        assert_eq!(k.hamming_distance_256(&zero, &ones), 256,
                   "{} (kind {:?}): hamming_distance_256(zero, ones) must be 256 \
                    (NEON wrap-around parity vector)", name, k.kind());
    }
}

#[test]
fn hamming_distance_batch_zero_probe_is_256_0_128_on_every_kernel() {
    let zero = parity_zero();
    let candidates = [parity_ones(), parity_zero(), parity_half()];
    for (name, k) in parity_kernels() {
        let mut out = [0u32; 3];
        k.hamming_distance_batch(&zero, &candidates, &mut out);
        assert_eq!(out, [256, 0, 128],
                   "{} (kind {:?}): hamming_distance_batch(zero, [ones, zero, half]) \
                    must be [256, 0, 128]", name, k.kind());
    }
}

#[test]
fn hamming_top_k_zero_probe_is_half_then_ones_on_every_kernel() {
    let zero = parity_zero();
    let candidates = [parity_ones(), parity_half()];
    for (name, k) in parity_kernels() {
        let top = k.hamming_top_k(&zero, &candidates, 2);
        assert_eq!(top, vec![(1usize, 128u32), (0usize, 256u32)],
                   "{} (kind {:?}): hamming_top_k(zero, [ones, half], 2) must be \
                    [(1, 128), (0, 256)] as (index, distance)", name, k.kind());
    }
}

// ----- Runtime selection
//
// select_kind is a pure function over an injected priority list and two
// predicates, so every branch is exercised here without changing the host.
// The factory result is then checked against the real predicates.

/// Injected priority for the selector vectors. The first entry is the
/// highest-priority kind, matching the Swift vector shape.
const INJECTED_PRIORITY: [KernelKind; 3] =
    [KernelKind::Neon, KernelKind::Simd, KernelKind::Scalar];

#[test]
fn select_kind_all_available_and_admitted_returns_first_entry() {
    let got = select_kind(&INJECTED_PRIORITY, |_| true, |_| true);
    assert_eq!(got, KernelKind::Neon,
               "when every kind is available and admitted, the first entry must win");
}

#[test]
fn select_kind_skips_unavailable_first_entry() {
    let got = select_kind(&INJECTED_PRIORITY, |k| k != KernelKind::Neon, |_| true);
    assert_eq!(got, KernelKind::Simd,
               "an unavailable first entry must be dropped, leaving the second");
}

#[test]
fn select_kind_skips_first_two_unavailable_entries() {
    // Four-entry priority so two leading kinds can be unavailable while a
    // third (Simd) survives. Mirrors the Swift vector where metal and neon
    // are unavailable and simd is selected.
    let priority = [KernelKind::Neon, KernelKind::Avx2, KernelKind::Simd, KernelKind::Scalar];
    let got = select_kind(
        &priority,
        |k| k != KernelKind::Neon && k != KernelKind::Avx2,
        |_| true,
    );
    assert_eq!(got, KernelKind::Simd,
               "with the first two entries unavailable, the third (Simd) must be selected");
}

#[test]
fn select_kind_skips_available_but_not_admitted_entry() {
    let got = select_kind(&INJECTED_PRIORITY, |_| true, |k| k != KernelKind::Neon);
    assert_eq!(got, KernelKind::Simd,
               "an available entry that is not admitted must be skipped");
}

#[test]
fn select_kind_with_only_scalar_available_returns_scalar() {
    let got = select_kind(&INJECTED_PRIORITY, |k| k == KernelKind::Scalar, |_| true);
    assert_eq!(got, KernelKind::Scalar,
               "when only Scalar survives, the selector must return Scalar");
}

#[test]
fn select_kind_with_no_survivors_returns_scalar() {
    assert_eq!(select_kind(&INJECTED_PRIORITY, |_| false, |_| true), KernelKind::Scalar,
               "no available kind must fall back to Scalar");
    assert_eq!(select_kind(&[], |_| true, |_| true), KernelKind::Scalar,
               "an empty priority list must fall back to Scalar");
}

#[test]
fn selection_priority_is_simd_then_scalar_and_excludes_avx512() {
    assert_eq!(SELECTION_PRIORITY, [KernelKind::Simd, KernelKind::Scalar],
               "the real selection list is Simd then Scalar");
    assert!(!SELECTION_PRIORITY.contains(&KernelKind::Avx512),
            "AVX-512 is explicit-only and must never appear in the selection list");
}

#[test]
fn is_available_reports_host_reality_for_each_kind() {
    assert_eq!(is_available(KernelKind::Simd), cfg!(feature = "simd-nightly"),
               "Simd is available only when the simd-nightly feature is compiled in");
    assert!(is_available(KernelKind::Scalar), "Scalar is always available");
    assert!(!is_available(KernelKind::Neon), "there is no Rust NEON kernel");
    assert!(!is_available(KernelKind::Avx2), "there is no Rust AVX2 kernel");
    assert!(!is_available(KernelKind::Avx512),
            "AVX-512 is explicit-only and never available to selection");
}

#[test]
fn is_admitted_reports_measured_decisions_for_each_kind() {
    assert_eq!(is_admitted(KernelKind::Simd), cfg!(target_arch = "aarch64"),
               "Simd is admitted on aarch64 only (measured on Apple silicon)");
    assert!(is_admitted(KernelKind::Scalar), "Scalar is always admitted");
    assert!(!is_admitted(KernelKind::Neon),
            "Neon is not admitted (DECISION_HAMMING_BACKENDS_2026-05-17: NEON ~193x slower than SIMD)");
    assert!(!is_admitted(KernelKind::Avx2), "Avx2 is not admitted");
    assert!(!is_admitted(KernelKind::Avx512), "Avx512 is not admitted to selection");
}

#[test]
fn real_predicates_select_simd_only_on_aarch64_with_simd_nightly() {
    let expected = if cfg!(all(target_arch = "aarch64", feature = "simd-nightly")) {
        KernelKind::Simd
    } else {
        KernelKind::Scalar
    };
    assert_eq!(select_kind(&SELECTION_PRIORITY, is_available, is_admitted), expected,
               "the real predicates must select Simd on aarch64 with simd-nightly, else Scalar");
}

#[test]
fn for_current_platform_kind_equals_selector_over_real_predicates() {
    let selected = select_kind(&SELECTION_PRIORITY, is_available, is_admitted);
    let k = PortableKernel::for_current_platform();
    assert_eq!(k.kind(), selected,
               "for_current_platform must return of_kind(select_kind(real predicates)); \
                got {:?}", k.kind());
}
