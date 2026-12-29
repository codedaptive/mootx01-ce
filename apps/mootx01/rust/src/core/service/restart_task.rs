//! Stops and starts a registered task.

use super::powershell::powershell;
use super::ps_quote::ps_quote;

/// Stop + start a registered task (upgrade restart path).
#[cfg(target_os = "windows")]
pub fn restart_task(task_name: &str) -> Result<(), String> {
    let cmd = format!(
        "if (-not (Get-ScheduledTask -TaskName {name} -ErrorAction SilentlyContinue)) {{ \
           throw 'task not registered' \
         }}; \
         Stop-ScheduledTask -TaskName {name} -ErrorAction SilentlyContinue; \
         Start-ScheduledTask -TaskName {name}",
        name = ps_quote(task_name),
    );
    powershell(&cmd).map(|_| ())
}
