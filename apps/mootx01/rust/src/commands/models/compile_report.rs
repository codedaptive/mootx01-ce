use std::path::Path;
use std::process::ExitStatus;

use model_runtime_kit::ModelComputeUnit;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompileReport {
    pub lines: Vec<String>,
}

impl CompileReport {
    pub fn new(directory: &Path, stdout: &str, exit: Result<ExitStatus, String>, units: &[ModelComputeUnit]) -> Self {
        let mut lines: Vec<String> = stdout.lines().filter(|line| !line.is_empty() && !line.starts_with("compiling "))
            .map(String::from).collect();
        let death = match exit {
            Ok(status) if status.success() => None,
            Ok(status) => Some(described(status)),
            Err(error) => Some(error),
        };
        if let Some(death) = death {
            let leaf = directory.file_name().map_or_else(|| directory.display().to_string(), |name| name.to_string_lossy().into_owned());
            fill_in_death(&mut lines, stdout, &leaf, units, &death);
        }
        Self { lines }
    }

    pub fn suffix(&self) -> String {
        if self.lines.is_empty() { return String::new(); }
        format!("; compile: {}", self.lines.join(", "))
    }
}

fn fill_in_death(lines: &mut Vec<String>, stdout: &str, leaf: &str, units: &[ModelComputeUnit], death: &str) {
    let open: Vec<String> = stdout.lines().filter_map(|line| line.strip_prefix("compiling "))
        .filter(|pair| !lines.iter().any(|line| line.starts_with(&format!("{pair}: "))))
        .map(|pair| format!("{pair}: failed, mootai exited ({death})")).collect();
    if open.is_empty() {
        let reported = |unit: &ModelComputeUnit| lines.iter().any(|line| line.contains(&format!(" on {}: ", unit.as_str())));
        let failed: Vec<String> = units.iter().filter(|unit| !reported(unit))
            .map(|unit| format!("{leaf} on {}: failed, mootai exited ({death})", unit.as_str())).collect();
        lines.extend(failed);
        return;
    }
    lines.extend(open);
    for unit in units {
        let prefix = format!("{leaf} on {}: ", unit.as_str());
        if !lines.iter().any(|line| line.starts_with(&prefix)) {
            lines.push(format!("{prefix}failed, mootai exited ({death})"));
        }
    }
}

fn described(status: ExitStatus) -> String {
    if let Some(code) = status.code() { return code.to_string(); }
    #[cfg(unix)]
    {
        if let Some(signal) = std::os::unix::process::ExitStatusExt::signal(&status) { return format!("signal {signal}"); }
    }
    status.to_string()
}
