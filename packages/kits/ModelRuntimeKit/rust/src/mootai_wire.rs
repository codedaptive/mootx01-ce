//! Worker protocol 6 over this kit's `ModelHost`: which chip a request runs
//! on, the answer to it, and the slots and load states every answer carries.
//! No pipe code: `mootai`'s loop reads and writes the frames
//! (MODELRUNTIMEKIT_SPEC § The mootai wire). `health`, `encode`, `score` and
//! the classifier operations are the wire's own, the classifier runs answered
//! by the classifier worker's code (`run_on_backend`); any other request goes
//! to the operation a kit registered for it (`ModelHostLoaders::operation_for`).

mod load_stopped_by_refusal_rule;
mod hosted;
mod host_load;
mod backend_loader;
mod backend_loader_with_refusal;
mod walk_backend_loader;
mod walk_loss_from_runtime_failure;
mod engine_refused_by_rule;
mod compiling_ahead_by_model;
mod span_encoder_loader;
mod pair_scorer_loader;
mod package_id;
mod code;
mod unit_for;
mod no_slot;
mod decorate;
mod failure;
mod classifier_answer;
mod answer;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod walk_backend_loader_tests;
#[cfg(test)]
mod engine_refused_by_rule_tests;
#[cfg(test)]
mod refused_load_slot_tests;

pub use load_stopped_by_refusal_rule::*;
pub use hosted::*;
pub use backend_loader::*;
pub use backend_loader_with_refusal::*;
pub use walk_backend_loader::*;
pub use engine_refused_by_rule::*;
pub use span_encoder_loader::*;
pub use pair_scorer_loader::*;
pub use unit_for::*;
pub use no_slot::*;
pub use decorate::*;
pub use failure::*;
pub use answer::*;
