//! One process-owned native model runtime, shared by every estate coordinator.
//! The package descriptor is built from installed bytes before any engine load.
//!
//! Folder index, not a symbol: declares one module per item in
//! `process_model_runtime/` and re-exports the items the crate and its child
//! modules reach by a short path (`process_model_runtime::X`, `super::X`).

/// Arctic selector admission and the selected extractor: the standalone
/// selector or the finder package (`fact_finders_runtime.rs`), by the
/// package's architecture.
#[cfg(feature="arctic-selector")]
#[path="arctic_selector_runtime.rs"]
pub mod arctic_selector_runtime;
#[cfg(feature="arctic-selector")]
#[path="fact_finders_runtime.rs"]
mod fact_finders_runtime;
mod backend_registrations;
mod child_hosts;
mod registered_backend;
mod registered_without_child;
pub use backend_registrations::backend_registrations;
pub use child_hosts::child_hosts;

mod tiny_unit_static;
mod set_tiny_unit;
mod tiny_unit;
mod manager;
mod child_routed_factory;
mod child_routed_factory_load;
mod judge_backends;
mod product_backend;
mod mootai_child_static;
mod set_mootai_child;
mod mootai_child;
mod route_load;
mod in_process_factory;
mod in_process_factory_load;
mod tiny_extractor;
mod selection;
mod native_package_extractor;
mod native_package_extractor_selected;
mod tiny_extractor_selected;
mod native_extractor;
mod verify_installed_record;
mod installed_package_keys;
mod validate_installed_package;
#[cfg(feature="arctic-selector")]
mod judge_descriptor;
#[cfg(feature="arctic-selector")]
mod load_judge_package;
#[cfg(feature="arctic-selector")]
mod judge_load_refusal;
mod default_model_version;
#[cfg(any(feature="arctic-selector",feature="native-classifier",feature="native-recall-compression"))]
mod receipt_at;
#[cfg(any(feature="arctic-selector",feature="native-classifier",feature="native-recall-compression"))]
mod receipt_charge;
#[cfg(any(feature="arctic-selector",feature="native-classifier",feature="native-recall-compression"))]
mod short_peak_line;
#[cfg(any(feature="arctic-selector",feature="native-classifier",feature="native-recall-compression"))]
mod measured_charge;
mod present_receipt_bytes;
mod file;
mod physical_memory_bytes;
mod require_fits_budget;
mod process_budget;
#[cfg(all(any(test, feature="test-seams"), any(feature="arctic-selector", feature="native-classifier", feature="native-recall-compression")))]
mod hold_for_receipt_sampling;

pub use set_tiny_unit::set_tiny_unit;
pub use tiny_unit::tiny_unit;
pub use manager::manager;
pub use product_backend::product_backend;
pub use set_mootai_child::set_mootai_child;
pub use mootai_child::mootai_child;
pub use tiny_extractor::tiny_extractor;
pub use native_package_extractor::native_package_extractor;
pub use native_package_extractor_selected::native_package_extractor_selected;
pub use tiny_extractor_selected::tiny_extractor_selected;
pub use verify_installed_record::verify_installed_record;
pub use installed_package_keys::installed_package_keys;
pub use validate_installed_package::validate_installed_package;
#[cfg(feature="arctic-selector")]
pub use fact_finders_runtime::member_descriptors;
#[cfg(feature="arctic-selector")]
pub use judge_descriptor::judge_descriptor;
pub use default_model_version::DEFAULT_MODEL_VERSION;
pub(crate) use judge_backends::JUDGE_BACKENDS;
#[cfg(any(feature="arctic-selector",feature="native-classifier",feature="native-recall-compression"))]
pub(crate) use receipt_charge::receipt_charge;
#[cfg(any(feature="arctic-selector",feature="native-classifier",feature="native-recall-compression"))]
pub(crate) use short_peak_line::short_peak_line;
#[cfg(any(feature="arctic-selector",feature="native-classifier",feature="native-recall-compression"))]
pub(crate) use measured_charge::measured_charge;
pub(crate) use physical_memory_bytes::physical_memory_bytes;
pub(crate) use require_fits_budget::require_fits_budget;
#[cfg(all(any(test, feature="test-seams"), any(feature="arctic-selector", feature="native-classifier", feature="native-recall-compression")))]
pub use hold_for_receipt_sampling::hold_for_receipt_sampling;
use route_load::route_load;
#[cfg(feature="arctic-selector")]
use load_judge_package::load_judge_package;
#[cfg(feature="arctic-selector")]
use judge_load_refusal::JudgeLoadRefusal;
use in_process_factory::InProcessFactory;
use process_budget::process_budget;
pub(crate) use file::file;

#[cfg(any(test, feature="test-support"))]
pub mod native_package_fixtures;

#[cfg(all(feature="arctic-selector", any(test, feature="test-support")))]
pub mod judge_route_test_seams;

// The in-process manager the live receipt tests load through. Dev-only, not
// product API.
#[cfg(any(test, feature="test-seams"))]
mod in_process_manager;
#[cfg(any(test, feature="test-seams"))]
pub use in_process_manager::in_process_manager;

#[cfg(test)]
mod native_package_tests;
#[cfg(all(test, feature="arctic-selector"))]
mod native_package_judge_tests;
#[cfg(all(test, feature="arctic-selector"))]
mod native_package_test_support;
#[cfg(test)]
mod installed_package_tests;
#[cfg(test)]
mod mootai_route_tests;
