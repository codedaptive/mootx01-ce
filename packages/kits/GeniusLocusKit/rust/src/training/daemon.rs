// training/daemon.rs — training daemon. Composes the threshold gate and the
// enrichment pipeline into the `run_once` surface. Dormant ticks short-circuit
// and leave the watermark unchanged; active ticks fold the post-watermark tail
// and advance the watermark in place. Methods take `&mut self` because the
// daemon is driven from a single thread.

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

mod training_daemon;
mod training_daemon_report;
mod training_daemon_tick;

pub use training_daemon::TrainingDaemon;
pub use training_daemon_report::TrainingDaemonReport;
pub use training_daemon_tick::TrainingDaemonTick;
