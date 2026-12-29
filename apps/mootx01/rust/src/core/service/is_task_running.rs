//! Whether a scheduled task is running.

use super::powershell::powershell;
use super::ps_quote::ps_quote;

/// True when the scheduled task is currently running. Estate encryption
/// migration keys "restart afterwards" on this.
#[cfg(target_os = "windows")]
pub fn is_task_running(task_name: &str) -> bool {
    let cmd = format!(
        "if ((Get-ScheduledTask -TaskName {name} -ErrorAction SilentlyContinue).State -eq 'Running') \
         {{ exit 0 }} else {{ exit 1 }}",
        name = ps_quote(task_name),
    );
    powershell(&cmd).is_ok()
}
