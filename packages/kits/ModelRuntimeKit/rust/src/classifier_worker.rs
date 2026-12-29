//! The classifier worker's serving loop: the child side of the
//! `classifierLoad`, `classify`, `generate` and `classifierUnload` operations
//! of worker protocol 6. `mootai` answers these operations over the backend its
//! host lends (`run_on_backend`, `mootai_wire`); the parent's client of them is
//! `mootai_child` (`MootAIBackend`). The loop is the wire contract's second
//! implementation, tested against the same golden frames as Swift
//! (`CoreAIClassifierWorkerLoop`), so the contract stays one contract.

mod classifier_loader;
mod serve_classifier;
mod answer_classifier;
mod run_on_backend;
#[cfg(test)]
mod tests;

pub use classifier_loader::*;
pub use serve_classifier::*;
pub use answer_classifier::*;
pub use run_on_backend::*;
