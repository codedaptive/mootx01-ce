// codechi:test rit
use super::super::*;
use super::support::{files_under, run_enable_at, settings_backups, step_lines, MockDaemon, NO_PROJECTS};

#[test]
fn enable_rows() {
    let rows: [(&str, Option<bool>, bool, &str, bool); 5] = [
        ("re-enable", Some(true), true, "", true),
        ("fresh enable", None, true, "", true),
        ("enable over existing settings", Some(false), true, "", true),
        ("declined at the command", Some(false), false, "n\n", true),
        ("daemon down", None, true, "", false),
    ];
    for (label, already_merged, yes, input, alive) in rows {
        let home = tempfile::tempdir().unwrap();
        let claude_dir = home.path().join(".claude");
        let settings_path = claude_dir.join("settings.json");
        let hook_path = hook_script_path_for_home(home.path());
        let daemon = if alive { MockDaemon::alive(vec![]) } else { MockDaemon::dead() };
        if let Some(merged) = already_merged {
            let settings = if merged {
                merge_settings(json!({"theme": "dark"}), &hook_path.to_string_lossy())
            } else {
                json!({"theme": "dark"})
            };
            write_settings(&settings_path, &settings).unwrap();
        }
        let before = fs::read(&settings_path).ok();

        let (result, printed, errors) = run_enable_at(home.path(), yes, &daemon, input);

        match label {
            "re-enable" => {
                assert_eq!(result, Ok(()), "row {label}");
                assert_eq!(fs::read(&settings_path).ok(), before, "row {label}");
                assert!(settings_backups(&claude_dir).is_empty(), "row {label}");
                assert!(hook_path.exists(), "row {label}");
                assert!(has_sentinel(&fs::read_to_string(claude_dir.join("CLAUDE.md")).unwrap()), "row {label}");
                let expected = step_lines("  · ~/.claude/settings.json already configured (no changes)\n", &hook_path);
                assert!(printed.ends_with(&format!("{expected}{NO_PROJECTS}")), "row {label}: {printed}");
                assert_eq!(errors, "", "row {label}");
            }
            "fresh enable" => {
                assert_eq!(result, Ok(()), "row {label}");
                assert_eq!(read_settings(&settings_path).unwrap()["autoMemoryEnabled"], json!(false), "row {label}");
                assert!(settings_backups(&claude_dir).is_empty(), "row {label}");
                assert!(hook_path.exists(), "row {label}");
                assert!(has_sentinel(&fs::read_to_string(claude_dir.join("CLAUDE.md")).unwrap()), "row {label}");
                let expected = step_lines("  ✓ ~/.claude/settings.json updated\n", &hook_path);
                assert!(printed.ends_with(&format!("{expected}{NO_PROJECTS}")), "row {label}: {printed}");
                assert_eq!(errors, "", "row {label}");
            }
            "enable over existing settings" => {
                assert_eq!(result, Ok(()), "row {label}");
                assert_eq!(read_settings(&settings_path).unwrap()["autoMemoryEnabled"], json!(false), "row {label}");
                let backups = settings_backups(&claude_dir);
                assert_eq!(backups.len(), 1, "row {label}");
                assert_eq!(fs::read(&backups[0]).ok(), before, "row {label}");
                let expected = step_lines("  ✓ ~/.claude/settings.json updated (backup written)\n", &hook_path);
                assert!(printed.ends_with(&format!("{expected}{NO_PROJECTS}")), "row {label}: {printed}");
                assert_eq!(errors, "", "row {label}");
            }
            "declined at the command" => {
                assert_eq!(result, Ok(()), "row {label}");
                assert_eq!(fs::read(&settings_path).ok(), before, "row {label}");
                assert!(settings_backups(&claude_dir).is_empty(), "row {label}");
                assert!(!hook_path.exists(), "row {label}");
                assert!(!claude_dir.join("CLAUDE.md").exists(), "row {label}");
                assert!(printed.contains("Proceed? [y/N] "), "row {label}: {printed}");
                assert!(printed.ends_with("Cancelled — no changes made.\n"), "row {label}: {printed}");
            }
            _ => {
                assert_eq!(result, Err(EnableFailure::Refused), "row {label}");
                let port = crate::core::daemon_client::resolved_port();
                let expected = format!(
                    concat!(
                        "  ✗ MOOTx01 daemon not reachable at port {port}.\n",
                        "  Run `mootx01 serve` or check that the daemon is installed and running.\n",
                        "  Harness Memory Mode without a reachable estate would leave the session\n",
                        "  with no memory at all — refusing to enable.\n",
                    ),
                    port = port
                );
                assert_eq!(errors, expected, "row {label}");
                assert_eq!(printed, "", "row {label}");
                assert!(files_under(home.path()).is_empty(), "row {label}");
            }
        }
    }
}

#[cfg(unix)]
#[test]
fn enable_stops_when_settings_backup_fails() {
    use std::os::unix::fs::PermissionsExt;

    let home = tempfile::tempdir().unwrap();
    let claude_dir = home.path().join(".claude");
    let settings_path = claude_dir.join("settings.json");
    let hook_path = hook_script_path_for_home(home.path());
    fs::create_dir_all(&claude_dir).unwrap();
    fs::write(&settings_path, br#"{"theme":"dark"}"#).unwrap();
    fs::set_permissions(&claude_dir, fs::Permissions::from_mode(0o555)).unwrap();

    let (result, printed, _) = run_enable_at(home.path(), true, &MockDaemon::alive(vec![]), "");

    fs::set_permissions(&claude_dir, fs::Permissions::from_mode(0o755)).unwrap();
    let Err(EnableFailure::Failed(reason)) = result else {
        panic!("expected Failed, got {result:?}");
    };
    assert!(reason.starts_with("backup settings: "), "{reason}");
    assert_eq!(fs::read(&settings_path).unwrap(), br#"{"theme":"dark"}"#);
    assert!(!hook_path.exists());
    assert!(!claude_dir.join("CLAUDE.md").exists());
    assert!(settings_backups(&claude_dir).is_empty());
    assert!(!printed.contains("✓ ~/.claude/settings.json updated"), "{printed}");
}
