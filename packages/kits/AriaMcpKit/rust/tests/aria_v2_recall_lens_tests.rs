//! v2 recall and lens operations: the frozen argument grammars, the typed
//! service's release check, recipe projections, sensitivity redaction,
//! distillation savings, the precise-recall `bestSpan`, and the
//! reference-expansion limits.
//!
//! The tests live in `aria_v2_recall_lens_tests/`: one file per behaviour, with the
//! shared ids, argument builder and settings limits in `support.rs`.

mod support;

mod distillation_savings;
mod grammar;
mod precise_best_span;
mod recipe_projection;
mod reference_expansion_limits;
mod sensitivity_redaction;
mod typed_service;
