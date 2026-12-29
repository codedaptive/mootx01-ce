//! GeniusLocusKit self-report telemetry integration tests — per-estate rollups.
//!
//! Mirrors the Swift suite in
//! Tests/Integration/GeniusLocusKitIntegrationTests/GeniusLocusKitTelemetryTests.swift.
//! Section numbers correspond to the Swift suites:
//!
//!   §1 Disabled gate:       no metric emitted when monitoring is OFF.
//!   §2 Mount-state transitions: open emits mounted, close emits unmounted.
//!   §3 Provision:           provision metric with kind tag.
//!   §4 Lifecycle:           quiesce emits quiesced; drain emits draining + quiesced.
//!   §5 Noun count:          open emits noun_count=0 for a fresh estate.
//!   §6 Verb error:          stale handle (close on already-closed) does NOT emit verb_error.
//!   §7 Conformance gate:    estate state identical with monitoring ON vs OFF.
//!
//! The sections live in glk_telemetry_tests/: §1 in `disabled_gate.rs`, §2 and
//! §4 in `mount_state.rs`, §3 and §5 in `provision.rs`, §6 and §7 in
//! `conformance_gate.rs`, the storeError counters in `store_error_counters.rs`,
//! and the lock, sink and estate helpers in `support.rs`.
//!
//! ISOLATION STRATEGY
//! These tests manipulate the global Intellectus singleton (enabled flag +
//! installed sink). Rust integration tests run in parallel by default.
//!
//! Solution: all tests that touch the singleton acquire GLOBAL_LOCK for
//! their entire duration, using the same pattern as NeuronKit's
//! neuronkit_telemetry_tests.rs — a static OnceLock<Mutex<()>> with
//! poison-error recovery. This is the Rust parallel of the Swift
//! `.serialized` suite trait + `withIntellectusLock()` pattern.
//!
//! Every test that acquires the lock restores Intellectus to
//! disabled + NoOpSink before releasing, so the singleton is clean
//! for the next test regardless of execution order.
//!
//! The lock only orders the tests in THIS module and its pieces. Every integration test
//! file compiles into the one `integration` program (integration/main.rs),
//! so tests in other files run in the same process, in parallel, and
//! provision, open and close their own estates while a test here has the
//! capturing sink installed and monitoring on. Their metrics reach the sink,
//! which keeps only samples emitted on the thread that created it
//! (`CapturingSink::receive`), so no other test's estate is recorded. Most
//! assertions made with monitoring on that count or read a named metric also
//! read only the samples tagged with their own estate's `estate_id`
//! (`CapturingSink::named_for`), the filter the Swift twin needs because its
//! sink has no thread scoping. The unfiltered checks rely on the thread
//! scoping alone: the store-error test's two `count_named` counts
//! (store_error_counters.rs), the two `sink.count() > 0` checks
//! (conformance_gate.rs) and the four `sink.count() == 0` checks
//! (disabled_gate.rs).

// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical
// Swift+Rust implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need a SimHash, Hamming distance, OR-reduce, Fingerprint256 op,
// HammingNN top-K, HLC tick, AuditGate admit, MatrixDecay, audit-
// log fold, Bradley-Terry update, NMF, FFT, eigenvalue centrality,
// or any other substrate primitive, it's already in substrate-types,
// substrate-kernel, or substrate-ml.
// Specs: SUBSTRATETYPES_SPEC, SUBSTRATEKERNEL_SPEC and SUBSTRATEML_SPEC.
// Drift is caught by `make harness-validate-vectors`.
// ─────────────────────────────────────────────────────────────────

mod conformance_gate;
mod disabled_gate;
mod mount_state;
mod provision;
mod store_error_counters;
mod support;
