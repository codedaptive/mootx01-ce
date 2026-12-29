// training/gate.rs — training threshold gate.
//
// The manifest-set transition-count gate. Below the threshold the
// training daemon is dormant; at or above it the daemon is admitted
// and the enrichment pipeline runs. Transition counting includes only
// the five state-changing verbs (capture, mutate, withdraw, expunge,
// reanchor); read-only verbs (recall, propose, associate, learn,
// dreamCompact, migrate) are excluded so a calibrated threshold matches
// the cells the matrices see.
//
// Wall-clock age is intentionally NOT part of the gate per
// the training transition threshold.

mod training_threshold_decision;
mod training_threshold_gate;

pub use training_threshold_decision::TrainingThresholdDecision;
pub use training_threshold_gate::TrainingThresholdGate;
