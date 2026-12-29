// codechi:test rit
use std::os::unix::fs::PermissionsExt;

use super::super::*;

#[test]
fn disable_steps_stops_when_settings_backup_fails() {
    let sentinel_md = install_sentinel("# Existing content\n");
    let dir = tempfile::tempdir().unwrap();
    let claude_dir = dir.path().join(".claude");
    let settings_path = claude_dir.join("settings.json");
    let claude_md = claude_dir.join("CLAUDE.md");
    let hook_path = dir.path().join("hooks").join("capture-harness-memory.sh");
    let current = merge_settings(json!({ "other": 1 }), &hook_path.to_string_lossy());
    write_settings(&settings_path, &current).unwrap();
    fs::write(&claude_md, &sentinel_md).unwrap();
    fs::create_dir_all(hook_path.parent().unwrap()).unwrap();
    fs::write(&hook_path, "#!/bin/sh\n").unwrap();
    let settings_before = fs::read(&settings_path).unwrap();
    fs::set_permissions(&claude_dir, fs::Permissions::from_mode(0o555)).unwrap();
    let mut steps = Vec::new();

    let result = disable_steps(&settings_path, &claude_dir, &hook_path, current, &mut |s| steps.push(s));

    fs::set_permissions(&claude_dir, fs::Permissions::from_mode(0o755)).unwrap();
    let failure = result.expect_err("backup into a read-only .claude must fail");
    assert_eq!(failure.path, settings_path.display().to_string());
    assert_eq!((failure.settings_restored, failure.hook_removed), (false, false));
    assert!(failure.reason.starts_with("backup settings: "), "{}", failure.reason);
    assert_eq!(fs::read(&settings_path).unwrap(), settings_before);
    let backups: Vec<String> = fs::read_dir(&claude_dir).unwrap().flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| name.contains(".mootx01-bak-"))
        .collect();
    assert!(backups.is_empty(), "{backups:?}");
    assert!(steps.is_empty(), "{steps:?}");
    assert_eq!(fs::read_to_string(&hook_path).unwrap(), "#!/bin/sh\n");
    assert_eq!(fs::read_to_string(&claude_md).unwrap(), sentinel_md);
}
