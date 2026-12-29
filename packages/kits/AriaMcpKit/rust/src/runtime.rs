//! runtime.rs — the full server runtime: backend selection, telemetry
//! wiring, transport select (stdio vs resident HTTP + Autonomic Governor).
//!
//! Shared by both entry points, the `aria-mcp` dev binary and the product
//! `mootx01 serve` (apps/mootx01/rust), so both run the same resident-daemon
//! logic. The caller prepares the transport environment (`MOOTX01_HTTP_PORT`, …)
//! and calls `run()`; this function does not return until the transport stops
//! (stdin closes, or the HTTP loop exits). On fatal config errors it exits the
//! process.
//!
//! The estate is passed in as a `RuntimeEstate`: the caller resolved it from
//! the estate catalog (`--db`, `--in-memory`), and no environment value names
//! an estate here.
//!
//! In resident HTTP mode each served estate runs under an `EstateHost`
//! (`crate::estate_host`): the governor, the duty workers and the matrix
//! refresh. `run_mounted_with` runs one host for the default estate and one for
//! each mounted estate; the process-wide state (the Intellectus install, the
//! stats store, the server-metrics thread, the recall-settings install and the
//! transport) stays in `run_mounted_with`.
//!
//! This file holds the module list, the re-exports and the imports its
//! child modules share, and runs past the 150-line limit only for those lines; each item lives in `runtime/<item>.rs`
//! (or a child folder of it), and the in-crate unit tests in `runtime/tests/` and
//! `runtime/<item>_tests.rs`.

#[cfg(test)] mod stop_signal_tests;
#[cfg(test)] mod connection_secret_of_tests;
#[cfg(test)] mod dispatcher_hand_off_tests;
#[cfg(test)] mod install_mount_skip_reporter_tests;
#[cfg(test)] mod fact_extraction_cycle_error_tests;
#[cfg(test)] mod mount_host_config_tests;
#[cfg(test)] mod parse_http_port_tests;
mod typed_fact_extraction_cycle;
mod dispatcher_hand_off;
mod fact_extraction_cycle_error;
mod install_mount_skip_reporter;
mod mount_skip_reason;
mod mount_skip_report;
mod read_fact_extraction_preferences;
mod serve_stdio;
mod served_repeat;
mod stop_signal;
mod stop_signal_closer;
mod try_configure_mootai_child;
mod activate_and_build_extraction_cycle;
mod activate_lattice_scorer_from_settings;
mod activate_recall_compression_from_settings;
mod build_consolidation_cycle;
mod build_contradiction_sweep_cycle;
mod build_fact_extraction_cycle;
mod build_fact_extraction_settle_cycle;
mod build_observed_fact_extraction_settle_cycle;
mod command_line_mount_text;
mod configure_duty_limits_from_settings;
mod configure_mootai_child_from_settings;
mod configure_onnx_runtime_from_settings;
mod configured_extraction_cycle;
mod connection_secret_of;
mod cycle_clock;
mod describe_stop;
mod encoder_compute_units_for;
mod encoder_compute_units_in;
mod estate_file_key;
mod estate_file_key_impl;
mod estate_mount_spec;
mod extraction_cycle;
mod fact_chain_preferences;
mod fact_chain_preferences_impl;
mod fact_chain_preferences_debug;
mod fact_chain_settings;
mod fact_chain_settings_struct;
mod fact_chain_status_lines;
mod fact_package;
mod fact_section;
mod fact_selector_package;
#[cfg(feature = "arctic-selector")]
mod finder_router_bytes;
mod frozen_http_refusal_message;
mod frozen_http_refused;
mod http_bind_failure_line;
mod http_port_refusal;
mod http_port_refusal_message;
mod http_port_setting;
mod http_serve_failure_line;
mod install_recall_settings;
mod jev_judge_setup;
mod live_jev_key;
mod monitoring_flag_for_wiring;
mod mount_host_config;
mod mount_provenance;
mod mount_skip_line;
mod mootai_child_configuration;
mod nuextract_model_directory;
mod observer_should_enable;
mod open_default_estate;
mod opened_mount;
mod parse_http_port;
mod parse_max_body_bytes;
mod read_estate_preference;
mod read_fact_config;
mod redact_connection_password;
mod run;
mod run_mounted;
mod run_mounted_with;
#[cfg(feature = "test-seams")]
mod serve_launch_probe;
mod served_directory_key;
mod settings_directory_for;
mod settings_directory_of;
mod stats_store_path;
mod validate_mounts;
mod wait_for_retry;

use try_configure_mootai_child::try_configure_mootai_child;

pub use typed_fact_extraction_cycle::TypedFactExtractionCycle;
pub use fact_extraction_cycle_error::FactExtractionCycleError;
pub use install_mount_skip_reporter::install_mount_skip_reporter;
pub use mount_skip_reason::MountSkipReason;
pub use mount_skip_report::MountSkipReport;
pub use stop_signal::StopSignal;
pub use stop_signal_closer::StopSignalCloser;
pub(crate) use serve_stdio::serve_stdio;
use install_mount_skip_reporter::report_mount_skip;
use served_repeat::served_repeat;
pub use activate_and_build_extraction_cycle::activate_and_build_extraction_cycle;
pub use activate_lattice_scorer_from_settings::activate_lattice_scorer_from_settings;
pub use activate_recall_compression_from_settings::activate_recall_compression_from_settings;
pub use build_consolidation_cycle::build_consolidation_cycle;
pub use build_contradiction_sweep_cycle::build_contradiction_sweep_cycle;
pub use build_fact_extraction_cycle::build_fact_extraction_cycle;
pub use build_fact_extraction_settle_cycle::build_fact_extraction_settle_cycle;
pub use build_observed_fact_extraction_settle_cycle::build_observed_fact_extraction_settle_cycle;
pub use configure_duty_limits_from_settings::configure_duty_limits_from_settings;
pub use configure_mootai_child_from_settings::configure_mootai_child_from_settings;
pub use configure_onnx_runtime_from_settings::configure_onnx_runtime_from_settings;
pub use encoder_compute_units_for::encoder_compute_units_for;
pub use estate_mount_spec::EstateMountSpec;
pub use fact_chain_preferences::FactChainPreferences;
pub use fact_chain_settings::fact_chain_settings;
pub use fact_chain_settings_struct::FactChainSettings;
pub use fact_chain_status_lines::fact_chain_status_lines;
pub use fact_selector_package::fact_selector_package;
pub use frozen_http_refusal_message::frozen_http_refusal_message;
pub use frozen_http_refused::frozen_http_refused;
pub use http_port_refusal::HttpPortRefusal;
pub use http_port_setting::HttpPortSetting;
pub use install_recall_settings::install_recall_settings;
pub use jev_judge_setup::jev_judge_setup;
pub use live_jev_key::live_jev_key;
pub use mount_provenance::MountProvenance;
pub use observer_should_enable::observer_should_enable;
pub use parse_http_port::parse_http_port;
pub use read_fact_config::read_fact_config;
pub use redact_connection_password::redact_connection_password;
pub use run::run;
pub use run_mounted::run_mounted;
pub use run_mounted_with::run_mounted_with;
#[cfg(feature = "test-seams")]
pub use serve_launch_probe::install_serve_launch_probe;
pub use settings_directory_for::settings_directory_for;
pub use stats_store_path::stats_store_path;
pub use validate_mounts::validate_mounts;
pub(crate) use monitoring_flag_for_wiring::monitoring_flag_for_wiring;
pub(crate) use mootai_child_configuration::mootai_child_configuration;
pub(crate) use nuextract_model_directory::nuextract_model_directory;
pub(crate) use read_estate_preference::read_estate_preference;
use command_line_mount_text::command_line_mount_text;
use configured_extraction_cycle::configured_extraction_cycle;
use cycle_clock::CycleClock;
use describe_stop::describe_stop;
use encoder_compute_units_in::encoder_compute_units_in;
use estate_file_key::EstateFileKey;
use extraction_cycle::extraction_cycle;
use fact_package::fact_package;
use fact_section::fact_section;
#[cfg(feature = "arctic-selector")]
use finder_router_bytes::finder_router_bytes;
use http_bind_failure_line::http_bind_failure_line;
use http_serve_failure_line::http_serve_failure_line;
use mount_skip_line::mount_skip_line;
use open_default_estate::open_default_estate;
use opened_mount::OpenedMount;
use parse_max_body_bytes::parse_max_body_bytes;
use served_directory_key::served_directory_key;
use settings_directory_of::settings_directory_of;
use wait_for_retry::wait_for_retry;

// The fact chain's judge switch, used by `fact_chain_settings` and `FactChainSettings`, and by
// the tests through their `crate::runtime::*` glob.
use fact_extraction_kit::FactJudgeSwitch;
// The serve-failure test (`runtime/tests/http_failure_line_tests.rs`) drives the config-taking
// `run_http_loop`, which fails the same ways `run_http_dispatcher` does.
#[cfg(test)]
use crate::http_server::run_http_loop;

// Unix only: the install fixture is a `#!/bin/sh` script, and assert_installed_sibling_child signals it with /bin/kill.
// Dev-only, not product API: compiled under cfg(test) for the in-lib callers, and under the
// dev-only `test-seams` feature for the install tests in rust/tests/integration.
#[cfg(all(unix, any(test, feature = "test-seams")))]
pub mod mootai_install_test_support;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod mootai_child_settings_tests;
#[cfg(test)]
mod stats_store_read_failure_wiring_tests;
