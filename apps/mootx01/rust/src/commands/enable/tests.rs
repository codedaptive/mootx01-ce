// codechi:test rit
use super::*;
use std::path::PathBuf;

#[test]
fn features_env_enable_disable_round_trip() {
    let dir = tempfile::tempdir().unwrap();
    let config_dir = dir.path().join(".mootx01");
    let config_path = config_dir.join("features.env");
    fs::create_dir_all(&config_dir).unwrap();

    write_features_env(&config_path, "MOOTX01_MEMORY_TOOL", "1");
    let content = fs::read_to_string(&config_path).unwrap();
    assert!(content.contains("MOOTX01_MEMORY_TOOL=1"));

    write_features_env(&config_path, "MOOTX01_MEMORY_TOOL", "0");
    let content = fs::read_to_string(&config_path).unwrap();
    assert!(!content.contains("MOOTX01_MEMORY_TOOL="));
}

#[test]
fn features_env_preserves_other_vars() {
    let dir = tempfile::tempdir().unwrap();
    let config_dir = dir.path().join(".mootx01");
    let config_path = config_dir.join("features.env");
    fs::create_dir_all(&config_dir).unwrap();

    fs::write(&config_path, b"OTHER_VAR=hello\n").unwrap();

    write_features_env(&config_path, "MOOTX01_MEMORY_TOOL", "1");
    let content = fs::read_to_string(&config_path).unwrap();
    assert!(content.contains("OTHER_VAR=hello"));
    assert!(content.contains("MOOTX01_MEMORY_TOOL=1"));

    write_features_env(&config_path, "MOOTX01_MEMORY_TOOL", "0");
    let content = fs::read_to_string(&config_path).unwrap();
    assert!(content.contains("OTHER_VAR=hello"));
    assert!(!content.contains("MOOTX01_MEMORY_TOOL="));
}

/// Extracted pure logic from `features_env_set` for testability
/// (the real function reads HOME, which we can't control in tests).
fn write_features_env(config_path: &PathBuf, env_var: &str, value: &str) {
    let enabled = value != "0";
    let mut lines: Vec<String> = Vec::new();
    if config_path.exists() {
        if let Ok(content) = fs::read_to_string(config_path) {
            lines = content
                .lines()
                .filter(|l| !l.starts_with(&format!("{env_var}=")))
                .map(str::to_string)
                .collect();
        }
    }
    if enabled {
        lines.push(format!("{env_var}={value}"));
    }
    let content = lines.join("\n") + "\n";
    fs::write(config_path, content.as_bytes()).unwrap();
}
