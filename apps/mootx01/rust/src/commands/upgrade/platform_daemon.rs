use super::*;

/// Platform daemon control for the stop → work → start sequence. Linux:
/// the systemd unit. Windows: the scheduled task. Other platforms report
/// "not running" so the upgrade never tries to manage a daemon it has no
/// control surface for (the user was told to check).
pub(crate) struct PlatformDaemon;

impl DaemonControl for PlatformDaemon {
    fn is_running(&self) -> bool {
        #[cfg(target_os = "linux")]
        {
            crate::core::service::is_active(crate::core::service::DAEMON_UNIT)
        }
        #[cfg(target_os = "windows")]
        {
            crate::core::service::is_task_running(crate::core::service::DAEMON_TASK)
        }
        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        false
    }

    fn stop(&self) -> bool {
        #[cfg(target_os = "linux")]
        {
            crate::core::service::stop(crate::core::service::DAEMON_UNIT).is_ok()
        }
        #[cfg(target_os = "windows")]
        {
            crate::core::service::stop_task(crate::core::service::DAEMON_TASK).is_ok()
        }
        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        true
    }

    fn start(&self) -> bool {
        #[cfg(target_os = "linux")]
        {
            crate::core::service::restart(crate::core::service::DAEMON_UNIT).is_ok()
        }
        #[cfg(target_os = "windows")]
        {
            crate::core::service::restart_task(crate::core::service::DAEMON_TASK).is_ok()
        }
        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        true
    }
}
