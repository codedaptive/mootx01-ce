//! The judge stage through the model runtime: a judge package is loaded,
//! charged and unloaded by `ModelRuntimeManager` as every finder member and
//! the extractor are, so its memory is in the ledger and an idle judge gives
//! way to the next model.
//!
//! - A score is one classification (`RuntimeFactJudge`): the candidate and the
//!   span travel as JSON in the request text, under the one label `true`, and
//!   the backend (`FactJudgeRuntimeBackend`) answers that label's score with
//!   the judge's confidence.
//! - The product factory builds the backend from the package the activation
//!   validated (`FactJudgeBackendRegistry`): a fresh judge from the package's
//!   loader (`FactJudgeLoader`). Unloading drops it and its model. The registry
//!   keeps the package's template digest beside the loader
//!   (`judge_template_sha256`), which a mootai child judge load takes.
//!
//! Swift twin: `FactJudgeRuntime`.

mod backend_abi;
mod compile_judge;
mod descriptor;
mod fact_judge_backend_registry;
mod fact_judge_runtime_backend;
mod input_limit;
mod judge_load_failure;
mod judge_refusal;
mod model_runtime_backend_for_fact_judge_runtime_backend;
mod payload;
mod receipt_asset;
mod runtime_fact_judge;
mod score_millis;
mod task_recipe;
mod true_label;
#[cfg(test)]
mod tests;

pub use backend_abi::BACKEND_ABI;
pub use compile_judge::compile_judge;
pub use descriptor::descriptor;
pub use fact_judge_backend_registry::FactJudgeBackendRegistry;
pub use fact_judge_runtime_backend::FactJudgeRuntimeBackend;
pub use input_limit::INPUT_LIMIT;
pub(crate) use judge_load_failure::judge_load_failure;
pub(crate) use judge_refusal::judge_refusal;
pub(crate) use payload::Payload;
pub use runtime_fact_judge::RuntimeFactJudge;
pub use score_millis::SCORE_MILLIS;
pub use task_recipe::TASK_RECIPE;
pub use true_label::TRUE_LABEL;
