use crate::manager::{ManagerError, MootManager};

use super::{usage, ManagerCommand};

/// Run a parsed command against a started manager and return the text to print.
/// The caller owns process start/stop and the clock (`now` epoch seconds).
/// `Help` returns the usage text. `Serve` is not run here: the binary's `main`
/// owns it.
pub fn run(
    command: &ManagerCommand,
    manager: &mut MootManager,
    now_epoch: f64,
) -> Result<String, ManagerError> {
    match command {
        ManagerCommand::Help => Ok(usage().to_string()),
        ManagerCommand::MonitoringOn => {
            manager.set_monitoring(true)?;
            Ok("monitoring: ON".to_string())
        }
        ManagerCommand::MonitoringOff => {
            manager.set_monitoring(false)?;
            Ok("monitoring: OFF".to_string())
        }
        ManagerCommand::MonitoringStatus => {
            let on = manager.is_monitoring()?;
            Ok(format!("monitoring: {}", if on { "ON" } else { "OFF" }))
        }
        ManagerCommand::RetentionRun => {
            let deleted = manager.run_retention(now_epoch)?;
            Ok(format!("retention: rolled off {deleted} rows"))
        }
        ManagerCommand::Status => {
            let report = manager.status(now_epoch, 20)?;
            Ok(report.render_text())
        }
        ManagerCommand::Serve => {
            // `serve` is a long-running surface handled by the binary's `main`
            // (it owns the host lifecycle and blocks). Not a one-shot store
            // operation, so this driver does not run it.
            Ok("serve: handled by the resident host entry point".to_string())
        }
    }
}
