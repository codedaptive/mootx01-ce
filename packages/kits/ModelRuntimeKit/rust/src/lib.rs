//! Process-owned package admission and native engine lifetime, independent of estates.
mod package;
mod manager;
pub use package::*;
pub use manager::*;

mod memory_preference;
pub use memory_preference::*;

mod installed_package;
pub use installed_package::*;

mod lora;
pub use lora::*;

mod is_digest;

// Token ids split into float16-exact digits for engines that refuse int32 inputs.
mod token_id_split;
pub use token_id_split::TokenIdSplit;

mod check_xlm_tokenizer_pin;
pub use check_xlm_tokenizer_pin::check_xlm_tokenizer_pin;

// Process-wide loading rules (engine refusal rule, GPU-first models, ONNX
// Runtime threads) a model-hosting process sets before its first load.
pub mod process_policy;
// The model host: per-chip lanes and slots, load states, hosted models.
mod model_host;
pub use model_host::*;
// The bench workload over the host (`mootai bench`).
pub mod model_bench;
// The framed worker protocol 6 envelope the workers and `mootai` speak.
pub mod protocol;
// The measured-peak receipt in a package directory or beside a model asset.
pub mod export_receipt;
// The classifier worker loop: the child side of the classifier operations.
pub mod classifier_worker;
// Worker protocol 6 over the model host: dispatch, slots and load states.
pub mod mootai_wire;
pub mod compile_ahead;
// The parent's side of the process's one `mootai serve` child.
pub mod mootai_child;
#[cfg(test)]
mod quiet_backend;
#[cfg(feature = "test-seams")]
pub mod receipt_hold;

#[cfg(any(test, feature = "test-seams"))]
pub mod validation_support;
