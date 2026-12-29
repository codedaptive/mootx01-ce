//! Stops a registered task without unregistering it.

use super::powershell::powershell;
use super::ps_quote::ps_quote;

/// Stop a registered task WITHOUT unregistering it. Estate encryption
/// migration runs stop → clone → swap → start; `restart_task` (stop+start
/// in one call) cannot express that.
#[cfg(target_os = "windows")]
pub fn stop_task(task_name: &str) -> Result<(), String> {
    let cmd = format!(
        "if (-not (Get-ScheduledTask -TaskName {name} -ErrorAction SilentlyContinue)) {{ \
           throw 'task not registered' \
         }}; \
         Stop-ScheduledTask -TaskName {name}",
        name = ps_quote(task_name),
    );
    powershell(&cmd).map(|_| ())
}
