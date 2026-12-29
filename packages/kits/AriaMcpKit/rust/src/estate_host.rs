//! `EstateHost` — everything one served estate runs besides answering calls.
//!
//! A resident serve keeps an estate alive between requests: the Autonomic
//! Governor with its standing signals, the duty workers that pay the estate's
//! row debt, the derived-accelerator (matrix) launch, and the per-estate
//! resident wiring. One `EstateHost` owns all of that for ONE estate. The
//! default estate and every mounted estate use the same type, so a mounted
//! estate runs exactly what the default runs.
//!
//! # Ownership
//!
//! [`EstateHostOwnership`] says who ends the estate's life:
//!
//! - `Host` (a mount): the host closes the estate on stop and removes the
//!   `estate.pid` marker it wrote on start.
//! - `Caller` (the default estate): the host runs the same workers but never
//!   closes the estate and never writes a marker. The serve exit path does
//!   not close the default estate, and the app that launched the serve owns
//!   the default's marker.
//!
//! # Lifecycle
//!
//! `start` writes the marker (`Host` only), installs the per-estate wiring,
//! registers the standing signals and graph-analytics handler, and starts the
//! governor and the workers.
//! A second `start` while running is a no-op; a `start` after `stop` is an
//! error. A `start` that fails stops the host as `stop` does, so a `Host`
//! estate is closed and a later `start` is an error. `stop` is idempotent and
//! returns the same [`EstateHostStopReport`] on every call.
//!
//! Stop order, every step on the calling thread:
//!
//! 1. latch the one stop signal that the governor and every worker share, so
//!    no loop begins another claim and every sleeper wakes at once;
//! 2. join every worker and then the governor thread;
//! 3. `Host` only: take the coordinator lock and close the estate;
//! 4. `Host` only: join the matrix launch thread, whose wait ends because the
//!    close cancelled the refresh, and clear the estate's recall token scorer
//!    slot;
//! 5. `Host` only: remove the marker, but only when the close succeeded or
//!    the estate was already not open.
//!
//! A claim in progress is never cancelled: a worker checks the stop signal at
//! the top of each iteration, between claims, so stop waits for the claim the
//! worker is paying and no later claim starts.
//!
//! A worker also ends on its own, with no line, when its estate is no longer
//! open (GeniusLocusKit answers `EstateNotOpen`: closed, never opened or
//! mid-close), so closing an estate under a running host never leaves its
//! workers failing every cadence.
//!
//! # What a host never touches
//!
//! Process-wide state belongs to the caller: the Intellectus install, the
//! stats store, the server-metrics thread, the recall-settings install (a
//! coordinator-wide slot that points at the default estate), the model
//! directory resolver and the runtime accounting context. A host reads the
//! stats store it is handed and calls only per-handle coordinator setters.
//!
//! # Never drop a host while holding the coordinator lock
//!
//! `stop` and `Drop` take the coordinator lock to close the estate and join
//! threads that take the same lock. Dropping (or stopping) a host on a thread
//! that holds the coordinator lock deadlocks.
//!
//! Each item lives in its own file under `estate_host/`; this file holds only
//! the module lines and the public re-exports.

#[cfg(feature = "test-seams")]
pub mod launch_step;
#[cfg(feature = "test-seams")]
mod set_launch_probe;
#[cfg(feature = "test-seams")]
mod set_line_sink;
mod anomaly_sweep_body;
mod anomaly_sweep_line;
mod anomaly_sweep_pass;
#[cfg(feature = "test-seams")]
pub use anomaly_sweep_pass::anomaly_sweep_pass;
mod current_fact_cycle;
mod duty_debt_suffix;
mod duty_drain_body;
mod duty_drain_line_due;
mod duty_failure_line;
mod duty_guard;
mod duty_line_due;
mod duty_log_line;
mod duty_report_line;
mod duty_schedule;
mod enqueue_signal_duty;
pub use enqueue_signal_duty::enqueue_signal_duty;
mod estate_duty_state;
mod estate_duty_state_label;
mod estate_host_config;
mod estate_host_config_from_settings;
mod estate_host_drop;
mod estate_host_launch;
mod estate_host_matrix_refresh;
mod estate_host_new;
mod estate_host_ownership;
mod estate_host_readers;
mod estate_host_settings;
mod estate_host_start;
mod estate_host_status;
mod estate_host_status_accessors;
mod estate_host_stop;
mod estate_host_stop_report;
mod estate_host_workers;
mod estate_pid_marker;
mod fact_cycle;
mod fact_cycle_pass;
mod fact_cycle_slot;
mod fact_extraction_log_line;
mod fact_extraction_resolve_latch;
mod fact_extraction_startup_report;
#[cfg(feature = "test-seams")]
pub use fact_extraction_resolve_latch::FactExtractionResolveLatch;
mod fact_extraction_resolve_latch_reconcile;
mod fact_worker_body;
mod fail_closed_runtime_signals;
#[cfg(feature = "test-seams")]
pub use fail_closed_runtime_signals::fail_closed_runtime_signals;
mod governor_pool_paths;
mod graph_analytics_handler;
mod host;
mod host_state;
mod live_guard;
mod live_guard_drop;
mod managed_preference_signal_names;
mod preference_reconciler;
mod preference_reconciler_reconcile;
mod rebuild_fact_cycle;
#[cfg(feature = "test-seams")]
pub use rebuild_fact_cycle::rebuild_fact_cycle;
mod reconcile_runtime_signal;
mod record_fact_cycle;
mod record_ort_library;
mod startup_fact_extraction_signal;
#[cfg(feature = "test-seams")]
pub use startup_fact_extraction_signal::startup_fact_extraction_signal;
mod startup_fact_extraction_spec;
mod scout_filed_after;
mod worker_body;
#[cfg(test)]
mod anomaly_sweep_line_tests;
#[cfg(test)]
mod duty_debt_suffix_tests;
#[cfg(test)]
mod duty_drain_line_due_tests;
#[cfg(test)]
mod duty_failure_line_tests;
#[cfg(test)]
mod duty_line_due_tests;
#[cfg(test)]
mod duty_log_line_tests;
#[cfg(test)]
mod duty_report_line_tests;
#[cfg(test)]
mod duty_schedule_tests;
#[cfg(test)]
mod fact_cycle_pass_tests;
#[cfg(test)]
mod fact_extraction_log_line_tests;
#[cfg(test)]
mod fact_extraction_startup_report_tests;
#[cfg(test)]
mod reconcile_runtime_signal_tests;
#[cfg(test)]
mod scout_filed_after_tests;
#[cfg(test)]
mod startup_fact_extraction_spec_tests;

pub use estate_duty_state::EstateDutyState;
pub use estate_host_config::EstateHostConfig;
pub use estate_host_ownership::EstateHostOwnership;
pub use estate_host_status::EstateHostStatus;
pub use estate_host_stop_report::EstateHostStopReport;
pub use estate_pid_marker::EstatePidMarker;
pub use governor_pool_paths::GovernorPoolPaths;
pub use host::EstateHost;

