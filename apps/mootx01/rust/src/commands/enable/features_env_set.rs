use super::*;
use crate::core::home_dir::home_dir;

/// Toggle an environment variable in `~/.mootx01/features.env`.
///
/// `value = "1"` → set the variable; `value = "0"` → remove the variable.
/// The file is key=value lines, one per variable.  Missing file → created.
/// Other variables in the file are left intact.
pub(super) fn features_env_set(env_var: &str, value: &str, label: &str) -> ExitCode {
    let enabled = value != "0";
    let verb = if enabled { "Enabling" } else { "Disabling" };
    println!("{verb} {label}...");

    let config_dir = home_dir().join(".mootx01");
    let config_path = config_dir.join("features.env");

    let mut lines: Vec<String> = Vec::new();
    if config_path.exists() {
        match fs::read_to_string(&config_path) {
            Ok(content) => {
                lines = content
                    .lines()
                    .filter(|l| !l.starts_with(&format!("{env_var}=")))
                    .map(str::to_string)
                    .collect();
            }
            Err(e) => {
                eprintln!("  ✗ could not read {}: {e}", config_path.display());
                return ExitCode::FAILURE;
            }
        }
    }

    if enabled {
        lines.push(format!("{env_var}={value}"));
    }

    if let Err(e) = fs::create_dir_all(&config_dir) {
        eprintln!("  ✗ create config dir: {e}");
        return ExitCode::FAILURE;
    }
    let content = lines.join("\n") + "\n";
    if let Err(e) = fs::write(&config_path, content.as_bytes()) {
        eprintln!("  ✗ write {}: {e}", config_path.display());
        return ExitCode::FAILURE;
    }

    let status = if enabled { "enabled" } else { "disabled" };
    println!("  ✓ {label} {status}");
    println!("  Restart the daemon for the change to take effect.");
    ExitCode::SUCCESS
}
