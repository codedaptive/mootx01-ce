use super::powershell::powershell;
use super::ps_quote::ps_quote;
use super::read_task_actions::read_task_actions;
use super::repointed_task_actions::repointed_task_actions;

#[cfg(target_os = "windows")]
pub fn repoint_task_actions(task_name: &str, old_exe: &str, new_exe: &str) -> Result<bool, String> {
    let Some(repointed) = repointed_task_actions(&read_task_actions(task_name)?, old_exe, new_exe) else { return Ok(false) };
    let list = repointed.iter().map(|(execute, arguments)| match arguments.is_empty() {
        true => format!("(New-ScheduledTaskAction -Execute {})", ps_quote(execute)),
        false => format!("(New-ScheduledTaskAction -Execute {} -Argument {})", ps_quote(execute), ps_quote(arguments)),
    }).collect::<Vec<_>>().join(", ");
    powershell(&format!("Set-ScheduledTask -TaskName {} -Action @({list}) | Out-Null", ps_quote(task_name)))?;
    Ok(true)
}
