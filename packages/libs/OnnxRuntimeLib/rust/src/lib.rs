//! The one owner of ONNX Runtime initialization (RUST_ONNX_ENCODER_SPEC
//! Part 1).
//!
//! `ort::init_from(path).commit()` returns `Ok(true)` only for the first
//! environment a process commits; later commits return `Ok(false)` and keep
//! the first library. CorpusKit (the Arctic span encoder and the MiniLM cross
//! encoder) and ModelRuntimeKit (LLMLingua-2) both run ONNX graphs and do not
//! depend on each other, so whichever loaded second would read `Ok(false)` and
//! report its model unavailable. This lib sits below both: one path per
//! process, the same path again is success, a different path is a refusal, and
//! the application names the path once.
//!
//! The path is the one passed to `initialize`, else the one named through
//! `configure_library_path`, else `ORT_DYLIB_PATH`. A relative or missing path
//! is a refusal, never a search, and so is a path that is not valid UTF-8
//! (`ort` takes the path only as a string). Once a runtime is loaded, `initialize(None)`
//! returns that runtime and reads neither the configured path nor the
//! variable. Once a load has been refused, every later request that passes the
//! path checks is refused with the first refused path. AriaMcpKit calls
//! `configure_library_path` with the estate's `ort_library` before the serve,
//! the estate host and the dream runner open an estate, and the `mootx01`
//! command dispatch makes the same call before it routes any command
//! (SPEC § 6, G-1 (a)).

mod append_plugin;
mod apply_provider_list;
mod apply_win_ml_plugin;
mod build_platform;
mod cached_entry_has_partition;
mod cached_graph_entries;
#[cfg(any(windows, test))]
mod catalog_provider_name;
mod checked_cache_dir;
mod checked_library_path;
mod commit_refusal_class;
mod compute_unit;
mod compute_unit_label;
mod configure_library_path;
mod core_ml_compute_units;
mod default_cache_dir;
mod default_cache_dir_path;
mod describe_provider_lists;
mod device_type_from_raw;
mod disable_telemetry_at_program_start;
mod dispatch_provider;
mod environment_build;
mod environment_builder_environment_build;
mod ep_device_summary;
mod ep_ready_state;
#[cfg(any(windows, test))]
mod found_provider;
mod graph_path_bytes;
mod hardware_device_type;
mod initialize;
mod initialize_with;
mod install_execution_providers;
mod install_plugin;
mod library_carries;
mod library_path_environment_key;
mod list_refusal;
mod list_refusal_class;
mod list_refusal_class_from_code;
mod loaded_library_path;
mod no_provider_gap;
mod no_provider_gap_display;
mod onnx_runtime_error;
mod onnx_runtime_error_display;
mod onnx_runtime_error_std_error;
mod open_rung;
mod open_rung_session;
mod opened_rung;
mod ort_plugin_runtime;
mod ort_plugin_runtime_plugin_runtime;
mod ort_status;
mod plugin_runtime;
mod provider_catalog;
mod provider_description;
mod provider_description_name;
mod provider_entry;
mod provider_install;
mod provider_list;
mod provider_lists;
mod provider_options;
mod provider_platform;
mod ready_plugin_path;
#[cfg(any(windows, test))]
mod ready_state_from_raw;
mod registered_plugins;
mod remove_cached_graph;
mod require_loaded;
mod resolve_entry;
mod resolved_lists;
mod rung_cache_dir;
mod rung_cache_dir_from_default;
mod rung_error;
mod rung_error_display;
mod rung_error_std_error;
mod rung_providers;
mod rung_providers_for;
mod runtime_state;
mod select_ep_device;
mod system_catalog;
mod telemetry_off_environment_key;
mod telemetry_off_value;
#[cfg(test)]
mod test_setup;
#[cfg(windows)]
mod win_ml_catalog;
#[cfg(windows)]
mod win_ml_catalog_provider_catalog;
mod win_ml_library_name;
mod win_ml_plugin;
mod win_ml_plugin_providers;
mod win_ml_provider_name;

pub use apply_provider_list::apply_provider_list;
pub use cached_entry_has_partition::cached_entry_has_partition;
pub use cached_graph_entries::cached_graph_entries;
pub use compute_unit::ComputeUnit;
pub use configure_library_path::configure_library_path;
pub use default_cache_dir::default_cache_dir;
pub use disable_telemetry_at_program_start::disable_telemetry_at_program_start;
pub use initialize::initialize;
pub use install_execution_providers::install_execution_providers;
pub use library_path_environment_key::LIBRARY_PATH_ENVIRONMENT_KEY;
pub use list_refusal::ListRefusal;
pub use list_refusal_class::ListRefusalClass;
pub use loaded_library_path::loaded_library_path;
pub use no_provider_gap::NoProviderGap;
pub use onnx_runtime_error::OnnxRuntimeError;
pub use open_rung_session::open_rung_session;
pub use opened_rung::OpenedRung;
pub use provider_entry::ProviderEntry;
pub use provider_install::ProviderInstall;
pub use provider_list::ProviderList;
pub use provider_lists::provider_lists;
pub use remove_cached_graph::remove_cached_graph;
pub use rung_cache_dir_from_default::rung_cache_dir_from_default;
pub use rung_error::RungError;
pub use rung_providers::RungProviders;
pub use win_ml_plugin::WinMlPlugin;
