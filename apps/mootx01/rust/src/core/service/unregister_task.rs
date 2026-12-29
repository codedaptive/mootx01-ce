//! Stops and unregisters a logon task.

use super::powershell::powershell;
use super::ps_quote::ps_quote;

/// Stop + unregister a logon task. Quiet no-op when absent. Returns true
/// when the task existed.
#[cfg(target_os = "windows")]
pub fn unregister_task(task_name: &str) -> Result<bool, String> {
    let cmd = format!(
        "if (Get-ScheduledTask -TaskName {name} -ErrorAction SilentlyContinue) {{ \
           Stop-ScheduledTask -TaskName {name} -ErrorAction SilentlyContinue; \
           Unregister-ScheduledTask -TaskName {name} -Confirm:$false; \
           'EXISTED' \
         }} else {{ 'ABSENT' }}",
        name = ps_quote(task_name),
    );
    powershell(&cmd).map(|out| out.contains("EXISTED"))
}
