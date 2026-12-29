use std::process::Command;

use super::powershell_output::powershell_output;

#[cfg(target_os = "windows")]
pub(super) fn powershell(command: &str) -> Result<String, String> {
    let utf8_command = format!("[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding $false; {command}");
    match Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &utf8_command])
        .output()
    {
        Ok(o) if o.status.success() => Ok(powershell_output(&o.stdout)),
        Ok(o) => Err(powershell_output(&o.stderr)),
        Err(e) => Err(format!("cannot run powershell: {e}")),
    }
}
