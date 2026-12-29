//! core/service.rs — service-manager backends (spec §6).
//! Diagnostics: Linux `journalctl --user -u mootx01`; Windows Event Viewer, Application, source MOOTx01 (fatal exits).
//!
//! Pure generators (input → file content string) so the unit contract is
//! testable on any platform; the register/unregister wiring shells out to
//! the platform service manager and is runtime-guarded.
//!
//! Linux: per-user systemd units `~/.config/systemd/user/mootx01.service`
//! and `mootx01-mgr.service`, `systemctl --user enable --now`,
//! `Restart=on-failure`, `loginctl enable-linger` (best-effort) so the
//! daemon starts without an open session. Non-systemd hosts get the unit
//! text + manual instructions printed instead (spec §6: no sysvinit/openrc
//! in v1).
//!
//! Windows: per-user Task Scheduler logon tasks `mootx01` and `mootx01-mgr`
//! registered via PowerShell COM cmdlets (schtasks.exe denies ONLOGON triggers
//! to non-admins; COM permits user-scoped triggers without elevation). Task Scheduler has no per-task
//! environment block, so non-secret task environment values run through a
//! `cmd /c "set …&& …"` wrapper when needed. The mgr control token is kept
//! out of task metadata and loaded by moot-mgr from its user-local token file.
//! SCM services are out of scope for v1 (spec §6).
//!
//! The service generator functions (`daemon_unit`, `mgr_unit`,
//! `daemon_task_command`, `mgr_task_command`) return unit or command content
//! as plain strings, keeping them testable on any platform. The platform
//! registration wrappers (`register`, `register_task`) shell out to the
//! service manager and are runtime-guarded.
//!
//! The index of `service/`, one item per file; the unit and task names are
//! one table, `service/unit_names.rs`.

mod daemon_task_command;
mod daemon_unit;
mod install_encode_threads;
mod is_active;
mod mgr_task_command;
mod mgr_unit;
mod random_token;
mod register;
mod register_outcome;
mod repoint_task_launcher;
mod repointed_task_actions;
mod repointed_text;
mod restart;
mod stop;
mod systemd_available;
mod systemd_user_dir;
mod task_launcher_path;
mod unit_names;
mod unregister;
mod user_path_kind;
mod user_path_with;

// ---------------------------------------------------------------------------
// Windows Task Scheduler backend
// ---------------------------------------------------------------------------
#[cfg(target_os = "windows")]
mod is_task_running;
#[cfg(target_os = "windows")]
mod mgr_control_token_file;
#[cfg(target_os = "windows")]
mod powershell;
#[cfg_attr(not(windows), allow(dead_code))]
mod powershell_output;
#[cfg(target_os = "windows")]
mod ps_quote;
#[cfg(target_os = "windows")]
mod register_task;
#[cfg(target_os = "windows")]
mod read_task_actions;
#[cfg(target_os = "windows")]
mod repoint_task_actions;
#[cfg(target_os = "windows")]
mod repoint_user_path;
#[cfg(target_os = "windows")]
mod restart_task;
#[cfg(target_os = "windows")]
mod stop_processes;
#[cfg(target_os = "windows")]
mod stop_task;
#[cfg(target_os = "windows")]
mod unregister_task;
#[cfg(target_os = "windows")]
mod write_mgr_control_token;

pub use daemon_task_command::daemon_task_command;
pub use daemon_unit::daemon_unit;
pub use install_encode_threads::install_encode_threads;
pub use is_active::is_active;
pub use mgr_task_command::mgr_task_command;
pub use mgr_unit::mgr_unit;
pub use random_token::random_token;
pub(crate) use register::register;
pub use register_outcome::RegisterOutcome;
pub(crate) use repointed_task_actions::repointed_task_actions;
pub(crate) use repoint_task_launcher::repoint_task_launcher;
pub(crate) use repointed_text::repointed_text;
pub(crate) use restart::restart;
pub(crate) use stop::stop;
pub(crate) use systemd_available::systemd_available;
pub(crate) use systemd_user_dir::systemd_user_dir;
pub(crate) use task_launcher_path::task_launcher_path;
pub use unregister::unregister;
pub use user_path_kind::user_path_kind;
pub use user_path_with::user_path_with;
pub use unit_names::{DAEMON_TASK, DAEMON_UNIT, MGR_TASK, MGR_UNIT};
#[cfg(target_os = "windows")]
pub use is_task_running::is_task_running;
#[cfg(target_os = "windows")]
pub use mgr_control_token_file::mgr_control_token_file;
#[cfg(target_os = "windows")]
pub use register_task::register_task;
#[cfg(target_os = "windows")]
pub(crate) use read_task_actions::read_task_actions;
#[cfg(target_os = "windows")]
pub use repoint_task_actions::repoint_task_actions;
#[cfg(target_os = "windows")]
pub use repoint_user_path::repoint_user_path;
#[cfg(target_os = "windows")]
pub use restart_task::restart_task;
#[cfg(target_os = "windows")]
pub use stop_processes::stop_processes;
#[cfg(target_os = "windows")]
pub use stop_task::stop_task;
#[cfg(target_os = "windows")]
pub use unregister_task::unregister_task;
#[cfg(target_os = "windows")]
pub use write_mgr_control_token::write_mgr_control_token;
