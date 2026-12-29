//! GroundedSynthesis: the conscious recall recipe. It takes a recall frame,
//! recalls over the GLK recall-verb boundary, reranks (NeuronKit RRF/MMR), and
//! synthesizes the full recalled set into one `ContextDocument` for
//! foundation-model consumption.
//!
//! This is the end-to-end path `SubstrateML/GLK recall → NeuronKit reasoning →
//! CognitionKit recipe`. It uses no COW branches and no proposal rail. It is
//! conscious recall and synthesis only.
//!
//! Boundary discipline (B-1/B-2): the recipe holds no substrate state. The
//! only substrate read is the GLK `recall` verb. `synthesize` is read-only
//! (NeuronKit C-9) over the rows already materialised.
//!
//! Error surface: the recipe returns `Result<_, RecipeRunError>`. The capability
//! gate fails as `RecipeRunError::Recipe(RecipeError)`. A recall failure
//! propagates as `RecipeRunError::Substrate(SubstrateError)`. `RecipeError` is
//! the closed set of guard errors.

mod emit_recipe_complete;
mod emit_recipe_start;
mod grounded_output;
mod grounding_pool_bound;
mod metric_recipe_run;
mod public_capture_provenance;
mod run_grounded_synthesis;
mod run_grounded_synthesis_impl;
mod run_grounded_synthesis_with_provenance_gate;
mod run_grounded_synthesis_with_provenance_gate_and_scoring;

pub(crate) use emit_recipe_complete::emit_recipe_complete;
pub(crate) use emit_recipe_start::emit_recipe_start;
pub use grounded_output::GroundedOutput;
pub use grounding_pool_bound::GROUNDING_POOL_BOUND;
pub(crate) use metric_recipe_run::METRIC_RECIPE_RUN;
pub use run_grounded_synthesis::run_grounded_synthesis;
pub use run_grounded_synthesis_with_provenance_gate::run_grounded_synthesis_with_provenance_gate;
pub use run_grounded_synthesis_with_provenance_gate_and_scoring::run_grounded_synthesis_with_provenance_gate_and_scoring;

#[cfg(test)]
mod support;
#[cfg(test)]
mod tests;
