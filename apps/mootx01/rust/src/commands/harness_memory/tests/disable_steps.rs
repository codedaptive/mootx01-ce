// codechi:test rit
use super::super::*;

#[derive(Clone, Copy)]
enum Fixture {
    Full,
    HookDirectory,
    ClaudeMdDirectory,
}

#[test]
fn disable_steps_rows() {
    let sentinel_md = install_sentinel("# Existing content\n");
    let rows = [
        ("full fixture", Fixture::Full, vec![HarnessStep::Settings, HarnessStep::Hook, HarnessStep::ClaudeMd]),
        ("hook path is a directory", Fixture::HookDirectory, vec![HarnessStep::Settings]),
        ("CLAUDE.md is a directory", Fixture::ClaudeMdDirectory, vec![HarnessStep::Settings, HarnessStep::Hook]),
    ];
    for (label, fixture, expected_steps) in rows {
        let dir = tempfile::tempdir().unwrap();
        let claude_dir = dir.path().join(".claude");
        let settings_path = claude_dir.join("settings.json");
        let claude_md = claude_dir.join("CLAUDE.md");
        let hook_path = dir.path().join("hooks").join("capture-harness-memory.sh");
        let hook_str = hook_path.to_string_lossy().into_owned();
        let current = merge_settings(json!({ "other": 1 }), &hook_str);
        write_settings(&settings_path, &current).unwrap();
        fs::create_dir_all(hook_path.parent().unwrap()).unwrap();
        match fixture {
            Fixture::HookDirectory => fs::create_dir_all(hook_path.join("keep")).unwrap(),
            _ => fs::write(&hook_path, "#!/bin/sh\n").unwrap(),
        }
        match fixture {
            Fixture::ClaudeMdDirectory => fs::create_dir_all(&claude_md).unwrap(),
            _ => fs::write(&claude_md, &sentinel_md).unwrap(),
        }
        let mut steps = Vec::new();

        let result = disable_steps(&settings_path, &claude_dir, &hook_path, current, &mut |s| steps.push(s));

        assert_eq!(steps, expected_steps, "row {label}");
        assert_eq!(
            read_settings(&settings_path),
            Ok(json!({ "other": 1, "hooks": { "PreToolUse": [] } })),
            "row {label}"
        );
        match fixture {
            Fixture::Full => {
                assert_eq!(result, Ok(()), "row {label}");
                assert!(!hook_path.exists(), "row {label}");
                assert_eq!(fs::read_to_string(&claude_md).unwrap(), "# Existing content\n", "row {label}");
            }
            Fixture::HookDirectory => {
                let expected = HarnessStepFailure {
                    path: hook_str.clone(),
                    reason: "a directory, not the hook script mootx01 placed".to_string(),
                    settings_restored: true,
                    hook_removed: false,
                };
                assert_eq!(result, Err(expected), "row {label}");
                assert!(hook_path.join("keep").is_dir(), "row {label}");
                assert_eq!(fs::read_to_string(&claude_md).unwrap(), sentinel_md, "row {label}");
            }
            Fixture::ClaudeMdDirectory => {
                let failure = result.expect_err(label);
                assert_eq!(failure.path, claude_md.display().to_string(), "row {label}");
                assert_eq!((failure.settings_restored, failure.hook_removed), (true, true), "row {label}");
                assert!(!hook_path.exists(), "row {label}");
                assert!(claude_md.is_dir(), "row {label}");
            }
        }
    }
}

#[test]
fn disable_step_line_rows() {
    let hook_path = Path::new("/home/alice/.mootx01/hooks/capture-harness-memory.sh");
    let rows = [
        (HarnessStep::Settings, "  ✓ ~/.claude/settings.json restored (auto-memory re-enabled, hook removed)"),
        (HarnessStep::Hook, "  ✓ hook removed: /home/alice/.mootx01/hooks/capture-harness-memory.sh"),
        (HarnessStep::ClaudeMd, "  ✓ memory-governance block removed from ~/.claude/CLAUDE.md"),
    ];
    for (step, expected) in rows {
        assert_eq!(disable_step_line(step, hook_path), expected, "row {step:?}");
    }
}
