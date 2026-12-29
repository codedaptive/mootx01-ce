// training/mod.rs — module root for the GeniusLocusKit training daemon.
//
// References:
//   the training transition threshold: manifest-set transition-count gate, default 500.
//   Engineering cookbook §11 / §15: enrichment pipeline and daemon schedule.
//
// Conformance tests: `tests/training_parity.rs` covers the threshold decision,
// the enrichment-pass shape, and the daemon's tick output.

pub mod daemon;
pub mod gate;
pub mod pipeline;

pub use daemon::{TrainingDaemon, TrainingDaemonReport, TrainingDaemonTick};
pub use gate::{TrainingThresholdDecision, TrainingThresholdGate};
pub use pipeline::{EnrichmentPassResult, EnrichmentPipeline};
