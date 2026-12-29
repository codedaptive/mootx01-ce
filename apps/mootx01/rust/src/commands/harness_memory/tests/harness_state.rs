// codechi:test rit
//! Tests: Hook script content and uninstall cleanup (`remove_harness_state`).

use super::super::*;

#[test]
fn remove_harness_state_cleans_enabled_fixture() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();

    let settings_path = home.join(".claude").join("settings.json");
    fs::create_dir_all(settings_path.parent().unwrap()).unwrap();

    let hook_path = hook_script_path_for_home(home);
    let hook_path_str = hook_path.to_string_lossy().into_owned();

    let settings = merge_settings(json!({}), &hook_path_str);
    write_settings(&settings_path, &settings).unwrap();
    let settings_before = fs::read(&settings_path).unwrap();

    let claude_md = home.join(".claude").join("CLAUDE.md");
    let claude_content = install_sentinel("# Existing content\n");
    fs::write(&claude_md, claude_content.as_bytes()).unwrap();

    fs::create_dir_all(hook_path.parent().unwrap()).unwrap();
    fs::write(&hook_path, b"#!/bin/sh\nexec mootx01 hook-capture\n").unwrap();

    let changed = remove_harness_state(home).unwrap();
    assert!(changed, "must report changes when state was present");

    let updated = read_settings(&settings_path).unwrap();
    assert!(
        !hook_entry_present(&updated, &hook_path_str),
        "hook entry must be removed from settings.json"
    );
    assert!(
        updated.get("autoMemoryEnabled").is_none(),
        "autoMemoryEnabled must be removed"
    );

    let backups: Vec<_> = fs::read_dir(settings_path.parent().unwrap())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.file_name().unwrap().to_string_lossy().starts_with("settings.json.mootx01-bak-"))
        .collect();
    assert_eq!(backups.len(), 1, "one settings backup expected: {backups:?}");
    assert_eq!(fs::read(&backups[0]).unwrap(), settings_before, "backup holds the settings before removal");

    let updated_claude = fs::read_to_string(&claude_md).unwrap();
    assert!(
        !has_sentinel(&updated_claude),
        "CLAUDE.md sentinel must be removed"
    );

    assert!(!hook_path.exists(), "hook script must be deleted");
}

#[test]
fn remove_harness_state_rows() {
    let sentinel_md = install_sentinel("# Existing content\n");
    let rows: [(&str, Option<&str>, bool, Option<bool>, Option<Result<Value, String>>, Option<bool>); 3] = [
        ("clean home", None, false, Some(false), None, None),
        (
            "hook absent, auto-memory off",
            Some(r#"{"autoMemoryEnabled":false,"other":1}"#),
            false,
            Some(false),
            Some(Ok(json!({ "other": 1 }))),
            Some(false),
        ),
        (
            "settings.json unparsable",
            Some(r#"{"hooks":"#),
            true,
            None,
            Some(Err("parse settings.json: EOF while parsing a value at line 1 column 9".to_string())),
            Some(true),
        ),
    ];
    for (label, settings_in, hook_file, expected, settings_out, sentinel_out) in rows {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path();
        let claude_dir = home.join(".claude");
        let settings_path = claude_dir.join("settings.json");
        let claude_md = claude_dir.join("CLAUDE.md");
        let hook_path = hook_script_path_for_home(home);
        if let Some(body) = settings_in {
            fs::create_dir_all(&claude_dir).unwrap();
            fs::write(&settings_path, body).unwrap();
            fs::write(&claude_md, &sentinel_md).unwrap();
        }
        if hook_file {
            fs::create_dir_all(hook_path.parent().unwrap()).unwrap();
            fs::write(&hook_path, "#!/bin/sh\n").unwrap();
        }

        let result = remove_harness_state(home);

        match expected {
            Some(was_active) => assert_eq!(result, Ok(was_active), "row {label}"),
            None => {
                let expected = HarnessStepFailure {
                    path: settings_path.display().to_string(),
                    reason: "EOF while parsing a value at line 1 column 9".to_string(),
                    settings_restored: false,
                    hook_removed: false,
                };
                assert_eq!(result, Err(expected), "row {label}");
                assert_eq!(fs::read(&settings_path).unwrap(), settings_in.unwrap().as_bytes(), "row {label}");
            }
        }
        assert_eq!(hook_file, hook_path.is_file(), "row {label}");
        assert_eq!(settings_out, settings_path.exists().then(|| read_settings(&settings_path)), "row {label}");
        assert_eq!(
            sentinel_out,
            claude_md.exists().then(|| has_sentinel(&fs::read_to_string(&claude_md).unwrap())),
            "row {label}"
        );
    }
}

// ── hook_script_content uses absolute binary path ────────────────────────

#[test]
fn hook_script_content_uses_absolute_binary_path() {
    let content = hook_script_content("/home/alice/.mootx01/bin/mootx01");
    // Must exec the absolute path, not the bare binary name.
    assert!(
        content.contains("\"/home/alice/.mootx01/bin/mootx01\" hook-capture"),
        "hook script must exec the absolute binary path; got:\n{content}"
    );
    // Must not fall back to PATH-relative "mootx01".
    assert!(
        !content.contains("exec mootx01 hook-capture"),
        "hook script must not use bare PATH-relative binary name; got:\n{content}"
    );
}
