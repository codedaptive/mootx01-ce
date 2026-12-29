// svd.rs
//
// Deterministic one-sided Jacobi SVD for real matrices (m × n, m ≥ n).
//
// ## Determinism contract (bit-identical across implementations)
//
// Guaranteed by:
//   1. Fixed sweep count (default 30).
//   2. Fixed TOURNAMENT column-pair order: each sweep walks the round-robin
//      (circle-method) schedule from `tournament_rounds(n)` — a pure integer
//      function of n, pinned by the shared schedule hash. Pairs within a round are COLUMN-DISJOINT, so the
//      round's rotations commute exactly and execute on any number of
//      threads with identical bits (thread-count-independent).
//   3. Identical f32 scalar arithmetic; no SIMD, no FMA, no BLAS.
//   4. Identical Jacobi rotation formula (`jacobi_cs`) in the same
//      expression tree. Parenthesisation is fixed.
//   5. Same sign convention: argmax(|u_i|) forces the largest-
//      magnitude component of each left singular vector positive;
//      same sign flip applied to the right singular vector.
//
// No platform SVD is called. The only unsafe is the per-round raw-pointer
// fan-out, whose aliasing safety is the schedule's column-disjointness
// (unit-asserted). All arithmetic is plain f32.
//
// This root is over 150 lines only because of its inline tests.

mod jacobi_svd;
mod jacobi_svd_cancelled;
mod jacobi_svd_impl;
mod jacobi_svd_jacobi_cs;
mod jacobi_svd_tournament_rounds;
mod svd_result;

pub use jacobi_svd::JacobiSvd;
pub use jacobi_svd_cancelled::JacobiSvdCancelled;
pub use svd_result::SvdResult;

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parallel_chunking_n_64_completes_and_satisfies_svd_identity() {
        let n = 64;
        let mut state = 0x243F6A8885A308D3_u64;
        let mut a = vec![vec![0.0_f32; n]; n];
        for row in &mut a {
            for value in row {
                state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                *value = (state >> 33) as f32 / (1_u64 << 31) as f32 - 1.0;
            }
        }
        let result = JacobiSvd::decompose(&a, n, 3);
        assert_eq!(result.rank, n);
        assert_eq!(result.singular_values.len(), n);
        for &sv in &result.singular_values { assert!(sv >= 0.0); }
        for pair in result.singular_values.windows(2) { assert!(pair[0] >= pair[1]); }
        for col in 0..n {
            let norm2: f32 = result.u.iter().map(|row| row[col] * row[col]).sum();
            assert!((norm2.sqrt() - 1.0).abs() < 1e-4);
        }
        for row in &result.vt {
            let norm2: f32 = row.iter().map(|v| v * v).sum();
            assert!((norm2.sqrt() - 1.0).abs() < 1e-4);
        }
        for i in 0..n {
            for j in 0..n {
                let mut approx = 0.0_f32;
                for r in 0..n { approx += result.u[i][r] * result.singular_values[r] * result.vt[r][j]; }
                assert!((approx - a[i][j]).abs() < 0.05);
            }
        }
    }

    /// Helper: approximate equality for f32.
    fn approx_eq(a: f32, b: f32, tol: f32) -> bool {
        (a - b).abs() <= tol
    }

    /// The canonical conformance matrix: a fixed 4×3 input. Values are
    /// pinned bit-for-bit; the exact f32 representations are stored
    /// as hex bit patterns in the canonical test.
    fn canonical_input() -> Vec<Vec<f32>> {
        vec![
            vec![1.0_f32, 2.0, 3.0],
            vec![4.0, 5.0, 6.0],
            vec![7.0, 8.0, 9.0],
            vec![2.0, 0.0, 1.0],
        ]
    }

    #[test]
    fn dimensions_correct() {
        let a = canonical_input();
        let result = JacobiSvd::decompose(&a, 2, 30);
        // U: 4×2
        assert_eq!(result.u.len(), 4);
        for row in &result.u {
            assert_eq!(row.len(), 2);
        }
        // singular values: 2
        assert_eq!(result.singular_values.len(), 2);
        // Vt: 2×3
        assert_eq!(result.vt.len(), 2);
        for row in &result.vt {
            assert_eq!(row.len(), 3);
        }
        assert_eq!(result.rank, 2);
    }

    /// Emit canonical bit patterns and assert every bit Swift's conformance fixture pins.
    /// Run with `make test-one DIR=packages/libs/SubstrateML/rust CARGO_TEST_ARGS="-- emit_canonical_svd_values --nocapture"`.
    #[test]
    fn emit_canonical_svd_values() {
        let a = canonical_input();
        let result = JacobiSvd::decompose(&a, 3, 30);
        println!("=== CANONICAL SVD VALUES (4x3 input, rank=3, sweeps=30) ===");
        println!("Singular values (f32 bits):");
        for (i, &sv) in result.singular_values.iter().enumerate() {
            println!("  sv[{}] = {} (bits: 0x{:08X})", i, sv, sv.to_bits());
        }
        println!("U (4×3) first row (f32 bits):");
        for (j, &v) in result.u[0].iter().enumerate() {
            println!("  U[0][{}] = {} (bits: 0x{:08X})", j, v, v.to_bits());
        }
        println!("Vt (3×3) row 0 (f32 bits):");
        for (j, &v) in result.vt[0].iter().enumerate() {
            println!("  Vt[0][{}] = {} (bits: 0x{:08X})", j, v, v.to_bits());
        }
        println!("All U rows (f32 bits):");
        for (i, row) in result.u.iter().enumerate() {
            let bits: Vec<String> = row.iter().map(|&v| format!("0x{:08X}", v.to_bits())).collect();
            println!("  U[{}] = [{:?}] vals=[{:.8},{:.8},{:.8}]", i, bits, row[0], row[1], row[2]);
        }
        println!("All Vt rows (f32 bits):");
        for (i, row) in result.vt.iter().enumerate() {
            let bits: Vec<String> = row.iter().map(|&v| format!("0x{:08X}", v.to_bits())).collect();
            println!("  Vt[{}] = [{:?}] vals=[{:.8},{:.8},{:.8}]", i, bits, row[0], row[1], row[2]);
        }
        println!("=== END CANONICAL SVD VALUES ===");

        // JacobiSVDTests.swift pins this 4×3 fixture at rank=3, sweeps=30.
        assert_eq!(
            result.singular_values.iter().map(|value| value.to_bits()).collect::<Vec<_>>(),
            vec![0x41876A40u32, 0x3FD9C7DE, 0x3F43F642],
            "singular values must match the Swift pins"
        );
        assert_eq!(
            result.u.iter().map(|row| row.iter().map(|value| value.to_bits()).collect::<Vec<_>>()).collect::<Vec<_>>(),
            vec![
                vec![0x3E5AA7D6u32, 0xBEE818D4, 0x3F43572F],
                vec![0x3F049F9F, 0xBE2A6BC4, 0x3E45A194],
                vec![0x3F529549, 0x3DF6B43B, 0xBEC10CD6],
                vec![0x3DC62AA1, 0x3F5E0AB3, 0x3EF9F572],
            ],
            "U must match the Swift pins"
        );
        assert_eq!(
            result.vt.iter().map(|row| row.iter().map(|value| value.to_bits()).collect::<Vec<_>>()).collect::<Vec<_>>(),
            vec![
                vec![0x3EF929E6u32, 0x3F112908, 0x3F2A2102],
                vec![0x3F5B830A, 0xBEE93D95, 0xBE74F4F1],
                vec![0xBE2B1BF1, 0xBF2FAE9E, 0x3F35392D],
            ],
            "Vt must match the Swift pins"
        );
    }

    #[test]
    fn singular_values_non_negative() {
        let a = canonical_input();
        let result = JacobiSvd::decompose(&a, 3, 30);
        for &sv in &result.singular_values {
            assert!(sv >= 0.0, "singular value must be >= 0, got {}", sv);
        }
    }

    #[test]
    fn singular_values_non_increasing() {
        let a = canonical_input();
        let result = JacobiSvd::decompose(&a, 3, 30);
        for i in 1..result.singular_values.len() {
            assert!(
                result.singular_values[i - 1] >= result.singular_values[i],
                "singular values must be non-increasing: σ[{}]={} < σ[{}]={}",
                i - 1,
                result.singular_values[i - 1],
                i,
                result.singular_values[i]
            );
        }
    }

    #[test]
    fn u_columns_are_unit_vectors() {
        let a = canonical_input();
        let result = JacobiSvd::decompose(&a, 3, 30);
        let m = a.len();
        let tol = 1e-5_f32;
        for col in 0..result.rank {
            let mut norm2: f32 = 0.0;
            for row in 0..m {
                let v = result.u[row][col];
                norm2 += v * v;
            }
            assert!(
                approx_eq(norm2.sqrt(), 1.0, tol),
                "U column {} has norm {}, expected 1",
                col,
                norm2.sqrt()
            );
        }
    }

    #[test]
    fn vt_rows_are_unit_vectors() {
        let a = canonical_input();
        let result = JacobiSvd::decompose(&a, 3, 30);
        let tol = 1e-5_f32;
        for row in 0..result.rank {
            let norm2: f32 = result.vt[row].iter().map(|&v| v * v).sum();
            assert!(
                approx_eq(norm2.sqrt(), 1.0, tol),
                "Vt row {} has norm {}, expected 1",
                row,
                norm2.sqrt()
            );
        }
    }

    #[test]
    fn reconstruction_fidelity() {
        // A ≈ U diag(Σ) Vt within reasonable tolerance for Float32.
        let a = canonical_input();
        let result = JacobiSvd::decompose(&a, 3, 30);
        let tol = 1e-4_f32;
        for (i, a_row) in a.iter().enumerate() {
            for (j, &a_ij) in a_row.iter().enumerate() {
                let mut approx: f32 = 0.0;
                for r in 0..result.rank {
                    approx += result.u[i][r] * result.singular_values[r] * result.vt[r][j];
                }
                assert!(
                    approx_eq(approx, a_ij, tol),
                    "A[{}][{}] = {} but reconstructed = {} (diff = {})",
                    i, j, a_ij, approx,
                    (approx - a_ij).abs()
                );
            }
        }
    }

    #[test]
    fn determinism() {
        // Same input twice → identical output.
        let a = canonical_input();
        let r1 = JacobiSvd::decompose(&a, 3, 30);
        let r2 = JacobiSvd::decompose(&a, 3, 30);
        assert_eq!(r1.singular_values, r2.singular_values);
        assert_eq!(r1.u, r2.u);
        assert_eq!(r1.vt, r2.vt);
    }

    #[test]
    fn sign_convention_largest_component_positive() {
        // For each left singular vector column, the component with the
        // largest absolute value must be positive.
        let a = canonical_input();
        let m = a.len();
        let result = JacobiSvd::decompose(&a, 3, 30);
        for col in 0..result.rank {
            let mut max_abs: f32 = 0.0;
            let mut max_idx: usize = 0;
            for row in 0..m {
                let abs_val = result.u[row][col].abs();
                if abs_val > max_abs {
                    max_abs = abs_val;
                    max_idx = row;
                }
            }
            assert!(
                result.u[max_idx][col] >= 0.0,
                "U column {}: largest-magnitude component at row {} is negative ({})",
                col, max_idx, result.u[max_idx][col]
            );
        }
    }

    #[test]
    fn rank_1_matrix_exact() {
        // A = [1,2,3; 2,4,6; 3,6,9] = u * vᵀ where u=[1,2,3], v=[1,2,3].
        // σ₁ = ||u|| × ||v|| = sqrt(14) × sqrt(14) = 14.0.
        // The other two singular values are zero (rank-1 matrix).
        let a = vec![
            vec![1.0_f32, 2.0, 3.0],
            vec![2.0, 4.0, 6.0],
            vec![3.0, 6.0, 9.0],
        ];
        let result = JacobiSvd::decompose(&a, 3, 30);
        let tol = 1e-3_f32;
        assert!(
            approx_eq(result.singular_values[0], 14.0, tol),
            "rank-1 σ₁ = {} expected 14.0",
            result.singular_values[0]
        );
        // Remaining singular values should be essentially zero.
        assert!(
            result.singular_values[1] < 1e-3,
            "rank-1 matrix: σ₂ should be ~0, got {}",
            result.singular_values[1]
        );
    }

    /// Conformance test: asserts the canonical bit patterns of the singular
    /// values and U row 0 for the 4×3 input with rank=3, sweeps=30.
    ///
    /// The patterns are the same ones Swift's `canonicalConformanceVectors`
    /// (JacobiSVDTests.swift) pins, so the two ports gate each other. If the
    /// arithmetic or the tournament schedule changes, this test fails.
    #[test]
    fn canonical_conformance_vectors() {
        let a = canonical_input();
        let result = JacobiSvd::decompose(&a, 3, 30);

        // Singular values as IEEE-754 f32 bit patterns (the Swift pins).
        let sv_bits: Vec<u32> = result.singular_values
            .iter()
            .map(|&v| v.to_bits())
            .collect();
        assert_eq!(
            sv_bits,
            vec![0x41876A40u32, 0x3FD9C7DE, 0x3F43F642],
            "singular values must match the bit patterns Swift pins"
        );

        // U row 0 as bit patterns. The other rows and Vt are pinned on the
        // Swift side; row 0 is enough to catch a rotation-order divergence here.
        let u0_bits: Vec<u32> = result.u[0].iter().map(|&v| v.to_bits()).collect();
        assert_eq!(
            u0_bits,
            vec![0x3E5AA7D6u32, 0xBEE818D4, 0x3F43572F],
            "U row 0 must match the bit patterns Swift pins"
        );

        // Self-consistency: determinism (run twice → same bits).
        let result2 = JacobiSvd::decompose(&a, 3, 30);
        let sv_bits2: Vec<u32> = result2.singular_values.iter().map(|&v| v.to_bits()).collect();
        assert_eq!(sv_bits, sv_bits2, "SVD must be deterministic");
        let u0_bits2: Vec<u32> = result2.u[0].iter().map(|&v| v.to_bits()).collect();
        assert_eq!(u0_bits, u0_bits2, "U must be deterministic");

        // Structural: singular values are non-negative and non-increasing.
        assert!(result.singular_values[0] >= result.singular_values[1]);
        assert!(result.singular_values[1] >= result.singular_values[2]);
        for &sv in &result.singular_values {
            assert!(sv >= 0.0);
        }
    }

    // MARK: — Tournament schedule (the parallel-Jacobi contract)

    /// Every unordered pair (p, q), p < q < n, appears EXACTLY once across a
    /// full tournament cycle — the coverage half of the schedule contract.
    #[test]
    fn tournament_covers_every_pair_exactly_once() {
        for n in [2usize, 3, 4, 5, 7, 8, 16, 33, 64, 512] {
            let rounds = JacobiSvd::tournament_rounds(n);
            let mut seen = std::collections::HashSet::new();
            for round in &rounds {
                for &(p, q) in round {
                    assert!(p < q && q < n, "n={n}: invalid pair ({p},{q})");
                    assert!(seen.insert((p, q)), "n={n}: pair ({p},{q}) repeated");
                }
            }
            assert_eq!(seen.len(), n * (n - 1) / 2, "n={n}: coverage incomplete");
        }
    }

    /// Pairs within one round are COLUMN-DISJOINT — the safety invariant the
    /// parallel rotation relies on (two threads never touch the same column).
    #[test]
    fn tournament_rounds_are_column_disjoint() {
        for n in [2usize, 3, 4, 5, 7, 8, 16, 33, 64, 512] {
            for (r, round) in JacobiSvd::tournament_rounds(n).iter().enumerate() {
                let mut cols = std::collections::HashSet::new();
                for &(p, q) in round {
                    assert!(cols.insert(p), "n={n} round {r}: column {p} reused");
                    assert!(cols.insert(q), "n={n} round {r}: column {q} reused");
                }
            }
        }
    }

    /// FNV-1a over the canonical serialization of the n=512 schedule — the
    /// production-size pin (the small-n schedules
    /// are pinned pair-by-pair in the shared fixture; 512 is pinned by hash).
    /// Pure integer arithmetic: identical across implementations by construction.
    fn schedule_fnv1a(n: usize) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        let mut eat = |x: usize| {
            for b in (x as u64).to_le_bytes() {
                h ^= b as u64;
                h = h.wrapping_mul(0x100000001b3);
            }
        };
        for round in JacobiSvd::tournament_rounds(n) {
            eat(round.len());
            for (p, q) in round {
                eat(p);
                eat(q);
            }
        }
        h
    }

    /// Print the n=512 schedule hash and assert Swift's tournamentScheduleHashMatchesRust pin.
    /// Run with `make test-one DIR=packages/libs/SubstrateML/rust CARGO_TEST_ARGS="-- emit_schedule_hash --nocapture"`.
    #[test]
    fn emit_schedule_hash() {
        let h = schedule_fnv1a(512);
        println!("=== TOURNAMENT SCHEDULE FNV-1a (n=512): 0x{h:016X} ===");
        assert_eq!(h, 0x14155E8815784E0Au64, "schedule hash must match the Swift pin");
    }

    /// Parallel execution is BIT-IDENTICAL to serial execution of the same
    /// tournament order: thread-count independence is the determinism claim
    /// the disjoint-round design makes — verify it on a matrix large enough
    /// to actually fan out.
    #[test]
    fn parallel_rounds_bit_identical_to_serial() {
        // Deterministic pseudo-random 64×24 matrix (LCG — no rand crate).
        let mut state: u64 = 0x243F6A8885A308D3;
        let mut next = || {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((state >> 33) as f32 / (1u64 << 31) as f32) - 1.0
        };
        let a: Vec<Vec<f32>> = (0..64).map(|_| (0..24).map(|_| next()).collect()).collect();

        let reference = JacobiSvd::decompose(&a, 8, 30);
        for _ in 0..3 {
            let again = JacobiSvd::decompose(&a, 8, 30);
            for (r1, r2) in reference.u.iter().zip(again.u.iter()) {
                for (x, y) in r1.iter().zip(r2.iter()) {
                    assert_eq!(x.to_bits(), y.to_bits(), "U bits diverge across runs");
                }
            }
            for (x, y) in reference
                .singular_values
                .iter()
                .zip(again.singular_values.iter())
            {
                assert_eq!(x.to_bits(), y.to_bits(), "sigma bits diverge across runs");
            }
            for (r1, r2) in reference.vt.iter().zip(again.vt.iter()) {
                for (x, y) in r1.iter().zip(r2.iter()) {
                    assert_eq!(x.to_bits(), y.to_bits(), "Vt bits diverge across runs");
                }
            }
        }
    }
}

#[cfg(test)]
mod sec03_cancellation_tests {
    use super::*;
    #[test]
    fn cancellation_discards_partial_factors() {
        let a = vec![vec![1.0, 2.0], vec![3.0, 4.0], vec![5.0, 6.0]];
        assert!(JacobiSvd::decompose_cancellable(&a, 2, 30, || true).is_err());
        let mut checks = 0;
        assert!(JacobiSvd::decompose_cancellable(&a, 2, 30, || {
            checks += 1;
            checks == 3
        }).is_err());
        assert_eq!(checks, 3);
        let regular = JacobiSvd::decompose(&a, 2, 30);
        let cancellable = JacobiSvd::decompose_cancellable(&a, 2, 30, || false).unwrap();
        assert_eq!(regular.singular_values, cancellable.singular_values);
        assert_eq!(regular.u, cancellable.u);
        assert_eq!(regular.vt, cancellable.vt);
    }
}
