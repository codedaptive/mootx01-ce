use serde_json::Value;

use super::powershell::powershell;
use super::ps_quote::ps_quote;

#[cfg(target_os = "windows")]
pub fn read_task_actions(task_name: &str) -> Result<Vec<(String, String)>, String> {
    let json = powershell(&format!(
        "Get-ScheduledTask -TaskName {} -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Actions | Select-Object Execute,Arguments | ConvertTo-Json -Compress",
        ps_quote(task_name)
    ))?;
    if json.is_empty() { return Ok(Vec::new()); }
    let objects = match serde_json::from_str(&json).map_err(|e| format!("actions of task {task_name}: {e}"))? {
        Value::Array(items) => items,
        object => vec![object],
    };
    let field = |object: &Value, key: &str| object.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
    Ok(objects.iter().map(|o| (field(o, "Execute"), field(o, "Arguments"))).collect())
}
