//! core/gate_liveness_exit.rs — ends a resident process whose request gate has
//! stopped making progress (S-617 item 2, S-628). AriaMcpKit's gate liveness
//! monitor reports a gate that stayed full with no request completing past its
//! bound; a process in that state answers nothing but 503s and never recovers
//! by itself. The resident serve installs a reporter that carries its
//! configuration; it ends the process with `exit::GATE_LIVENESS` so the
//! service manager restarts it. Twin of Swift `ResidentLivenessExit`.

mod configuration;
mod effects;
mod effects_production;
mod end;
mod install;
mod installed_configuration;
mod keep_marker;
mod last_exit_report;
mod markers_to_remove;
mod reason;
mod report;
mod report_with;

pub use configuration::Configuration;
pub use effects::Effects;
pub use end::end;
pub use install::install;
pub use keep_marker::keep_marker;
pub use last_exit_report::last_exit_report;
pub use reason::reason;
pub use report::report;
pub use report_with::report_with;
