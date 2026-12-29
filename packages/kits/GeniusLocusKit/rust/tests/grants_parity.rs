// grants_parity.rs — Cross-port conformance tests for the grant subsystem.
// Sections:
//   GRT-01 — GF(p) Lagrange reconstruction
//   GRT-02 — HKDF scope-key derivation
//   GRT-03 — Coordinator grant surface integration
//   GRT-04 — Swift-pinned cross-port vectors
//   GRT-05 — CustodyMode enforcement on federated_recall (P0 blocker)
//   GRT-06 — InferenceRemainingBudget enforcement (P0 blocker)
//
// PAR-4-GL1 conformance gate. Three assertions must hold bit-identically
// between the Swift and Rust ports:
//
//   1. GF(p) reconstruction: the same K-of-N shares produce the same
//      Lagrange constant term on both platforms.
//
//   2. HKDF scope-key derivation: the same IKM + salt + info bytes produce
//      the same 32-byte scope key on both platforms.
//
//   3. Mode-1 / mode-2 / mode-3 round-trips through the coordinator grant
//      surface, verifying that the coordinator correctly orchestrates the
//      vault and store.
//
//   4. Swift-pinned cross-port vectors (GRT-04a through GRT-04d): the exact
//      bytes produced by the Swift ScopeKeyVault for fixed known inputs, for
//      all three custody modes and the session key. These tests genuinely fail
//      against the old buggy Rust info-string and seed construction, and pass
//      only after the BLOCKING-1 and BLOCKING-2 fixes.
//
// The GF(p) and HKDF expected values below are computed by running the
// corresponding Swift tests (ENC02_DecayDerivedKeyTests and HKDFTests)
// and reading their output. Both ports share the same seed, salt, and info
// values, so the expected bytes are the same file-level constant.
//
// Seed used in GF(p) tests: b"enc02-roundtrip-seed"
// Salt used in HKDF tests:  "mootx01.grant.scope-key.v1"
//
// Cross-port vector inputs (GRT-04):
//   IKM (identity key):   [0xABu8; 32]
//   Grant UUID:           12345678-1234-1234-1234-123456789ABC  (uppercase)
//   Grantee estate UUID:  ABCDEF01-2345-6789-ABCD-EF0123456789 (uppercase)
//   Mode-3 params:        threshold=2, total_shares=4, DriftRate::Slow
// Expected values cross-verified with Python HMAC-SHA256 HKDF using the
// same algorithm as `GrantHKDF` (SubstrateKernel HKDF.swift) and verified against the existing
// HKDFTests.grantDomainScopeKeyVector in SubstrateKernel (mode-1 value
// matches the Swift test vector exactly).

mod support;
mod lagrange_and_hkdf;
mod coordinator_grant_surface;
mod scope_key_vectors;
mod canonical_payload;
mod custody_mode_enforcement;
mod budget_enforcement;
mod concurrent_double_spend;
mod time_aging_custody;
mod mode3_parameter_guard;
