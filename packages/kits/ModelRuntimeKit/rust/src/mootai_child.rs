mod exchange_grace;
mod exchange_timeout;
mod resident_bytes_of;
mod mootai_child_limits;
mod mootai_child_limits_impl;
mod default_for_mootai_child_limits;
mod mootai_hosting;
mod mootai_hosting_impl;
mod mootai_health;
mod mootai_failure;
mod mootai_failure_impl;
mod display_for_mootai_failure;
mod error_for_mootai_failure;
mod mootai_uptime;
mod mootai_death_report;
mod child_setup;
mod children;
mod child_key;
mod hosting_part;
mod mootai_child_impl;
mod mootai_child_exchange;
mod mootai_child_hosting;
mod mootai_child_backends;
mod model_runtime_backend_factory_for_mootai_child;
mod mootai_model_child;
mod shared;
mod drop_for_shared;
mod state;
mod running;
mod in_flight;
mod outcome;
mod ending;
mod move_down;
mod move_up;
#[cfg(test)]
mod move_up_tests;
mod model_run_timeout;
#[cfg(test)]
mod model_run_timeout_tests;
mod model_child_impl;
#[cfg(test)]
mod model_child_test_seams;
mod model_child_hosting;
mod model_child_memory_sample;
mod model_child_backends;
mod model_child_packages;
mod model_child_exchange;
mod model_child_settled;
mod model_child_move_up;
mod model_child_requests;
mod model_child_received;
mod model_child_ready;
mod model_child_launch;
mod model_child_ended;
mod model_child_begin_stop;
mod model_child_state_access;
mod overdue_stop;
mod polled;
mod polled_impl;
mod is_no_such_child;
mod reap_policy;
mod reap_policy_impl;
mod fallback_stop;
mod fallback_stop_impl;
mod stop_ended;
mod stop_ended_impl;
mod drop_for_stop_ended;
mod run_stop;
mod forget;
mod unit_of;
mod checked;
mod monotonic_seconds;
mod is_executable_file;
mod no_sigpipe;
mod spawn_named;
mod spawn_stop;
mod kill_now;
mod reap_in_background;
mod poll_failure_notice;
mod exited_before;
mod kill_and_reap;
mod record_overdue;
mod crash_signal_if_ended;
mod crash_signal;
mod write_frames;
mod read_frames;
mod watch_idle;
mod mootai_backend;
mod mootai_backend_impl;
mod model_runtime_backend_for_mootai_backend;
#[cfg(all(test, unix))]
mod tests;
#[cfg(feature = "test-seams")]
pub mod test_seams;

pub use self::{exchange_grace::*, exchange_timeout::*, mootai_backend::*, mootai_child_limits::*, mootai_death_report::*,
    mootai_failure::*, mootai_health::*, mootai_hosting::*, mootai_uptime::*, model_run_timeout::*};
pub(crate) use self::mootai_model_child::*;
use self::{checked::*, child_key::*, child_setup::*, children::*, crash_signal::*, crash_signal_if_ended::*, ending::*, exited_before::*, fallback_stop::*, forget::*,
    hosting_part::*, in_flight::*, is_executable_file::*, is_no_such_child::*, kill_and_reap::*, kill_now::*, monotonic_seconds::*, move_down::*, move_up::*,
    no_sigpipe::*, outcome::*, overdue_stop::*, poll_failure_notice::*, polled::*, read_frames::*, reap_in_background::*,
    reap_policy::*, record_overdue::*, resident_bytes_of::*, run_stop::*, running::*, shared::*, spawn_named::*,
    spawn_stop::*, state::*, stop_ended::*, unit_of::*, watch_idle::*, write_frames::*};

#[derive(Clone)]
pub struct MootAIChild {
    setup: std::sync::Arc<ChildSetup>,
    children: std::sync::Arc<std::sync::Mutex<Children>>,
}
