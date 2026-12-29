//! `selected_extractor` reads the package manifest's `architecture` and builds
//! the standalone Arctic selector here or the finder package
//! (`fact_finders_runtime.rs`); a v1 GLiClass package is refused by name and
//! any other architecture refused.
//!
//! Folder index: each item lives in its own file under
//! `arctic_selector_runtime/`. This file is loaded by `#[path]` from
//! `process_model_runtime.rs`, so every `mod` line names its file with an
//! explicit `#[path]` relative to this file's directory.
#[path = "arctic_selector_runtime/selector_kind_enum.rs"]
mod selector_kind_enum;
#[path = "arctic_selector_runtime/selector_kind.rs"]
mod selector_kind;
#[path = "arctic_selector_runtime/judge_package.rs"]
mod judge_package;
#[path = "arctic_selector_runtime/judge_refusal.rs"]
mod judge_refusal;
#[path = "arctic_selector_runtime/refused.rs"]
mod refused;
#[path = "arctic_selector_runtime/identity_input.rs"]
mod identity_input;
#[path = "arctic_selector_runtime/judged.rs"]
mod judged;
#[path = "arctic_selector_runtime/selected_extractor.rs"]
mod selected_extractor;
#[path = "arctic_selector_runtime/standalone_selector_struct.rs"]
mod standalone_selector_struct;
#[path = "arctic_selector_runtime/standalone_selector.rs"]
mod standalone_selector;
#[path = "arctic_selector_runtime/selector_descriptor.rs"]
mod selector_descriptor;
#[path = "arctic_selector_runtime/selector_policy.rs"]
mod selector_policy;
#[path = "arctic_selector_runtime/selector_policy_for_onnx_arctic_selector.rs"]
mod selector_policy_for_onnx_arctic_selector;
#[cfg(test)]
#[path = "arctic_selector_runtime/selector_policy_for_standalone_selector_stand_in.rs"]
mod selector_policy_for_standalone_selector_stand_in;
#[path = "arctic_selector_runtime/managed_selector.rs"]
mod managed_selector;
#[path = "arctic_selector_runtime/managed_selector_fact_span_list_selector.rs"]
mod managed_selector_fact_span_list_selector;
#[path = "arctic_selector_runtime/selector_runtime.rs"]
mod selector_runtime;
#[path = "arctic_selector_runtime/selector_runtime_for_model_runtime_manager.rs"]
mod selector_runtime_for_model_runtime_manager;
#[path = "arctic_selector_runtime/managed_selector_find_on.rs"]
mod managed_selector_find_on;
#[path = "arctic_selector_runtime/backend.rs"]
mod backend;
#[path = "arctic_selector_runtime/load_member_backend.rs"]
mod load_member_backend;
#[path = "arctic_selector_runtime/load_backend.rs"]
mod load_backend;
#[path = "arctic_selector_runtime/backend_model_runtime_backend.rs"]
mod backend_model_runtime_backend;
#[path = "arctic_selector_runtime/selected_recipe.rs"]
mod selected_recipe;
#[path = "arctic_selector_runtime/selected_library_digest.rs"]
mod selected_library_digest;

use backend::Backend;
pub(super) use identity_input::identity_input;
pub(super) use judge_package::judge_package;
pub(super) use judged::judged;
pub(super) use load_backend::load_backend;
pub(super) use load_member_backend::load_member_backend;
use managed_selector::ManagedSelector;
pub(super) use refused::refused;
pub(super) use selected_extractor::selected_extractor;
pub use selected_library_digest::selected_library_digest;
use selected_recipe::selected_recipe;
use selector_descriptor::selector_descriptor;
use selector_kind::selector_kind;
use selector_kind_enum::SelectorKind;
use selector_policy::SelectorPolicy;
use selector_runtime::SelectorRuntime;
use standalone_selector::standalone_selector;
use standalone_selector_struct::StandaloneSelector;

#[cfg(test)]
#[path = "arctic_selector_runtime/recipe_tests.rs"]
mod recipe_tests;
#[cfg(test)]
#[path = "arctic_selector_runtime/judge_package_tests.rs"]
mod judge_package_tests;
