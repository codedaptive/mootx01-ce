//! commands/upgrade_agents_hold_platform.rs — the upgrade's daemon hold on
//! this platform's service manager: the systemd user unit on Linux, the Task
//! Scheduler task on Windows. It drives the real service manager, so it has
//! no unit test; the hold's logic is tested in `upgrade_agents_hold`.

use super::upgrade_agents_hold::UpgradeAgentsHold;

/// The hold for this platform. None with `no_restart` (the daemon is left as
/// it is), on Linux without a per-user systemd, and on a platform with no
/// service manager the upgrade drives. A daemon that is not running counts
/// as stopped.
pub(crate) fn platform_agents_hold(no_restart: bool) -> Option<UpgradeAgentsHold> {
    if no_restart {
        return None;
    }
    #[cfg(target_os = "linux")]
    {
        use crate::core::service;
        if !service::systemd_available() {
            return None;
        }
        Some(UpgradeAgentsHold {
            label: service::DAEMON_UNIT.to_string(),
            stop_daemon: Box::new(|| !service::is_active(service::DAEMON_UNIT) || service::stop(service::DAEMON_UNIT).is_ok()),
            restart: Box::new(super::install_convergence::restart_services),
        })
    }
    #[cfg(target_os = "windows")]
    {
        use crate::core::service;
        Some(UpgradeAgentsHold {
            label: service::DAEMON_TASK.to_string(),
            stop_daemon: Box::new(|| {
                !service::is_task_running(service::DAEMON_TASK) || service::stop_task(service::DAEMON_TASK).is_ok()
            }),
            restart: Box::new(super::install_convergence::restart_services),
        })
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    None
}
