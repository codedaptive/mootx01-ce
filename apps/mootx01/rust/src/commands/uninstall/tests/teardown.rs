// codechi:test zit
use std::cell::Cell;
use std::path::Path;
use std::process::ExitCode;

use super::super::*;
use super::support::*;

#[test]
fn teardown_runs_the_harness_step_before_any_removal_and_stops_on_failure() {
    let rows: Vec<Row> = vec![
        (
            "hook step fails",
            enabled_with_hook_directory,
            true,
            false,
            0,
            true,
            Output::At(hook_path, ": a directory, not the hook script mootx01 placed; ~/.claude/settings.json restored; nothing else was removed.\n"),
        ),
        ("settings step fails", unparsable_settings, true, false, 0, false, Output::At(settings_path, ": EOF while parsing a value at line 1 column 9; nothing was removed.\n")),
        (
            "both done",
            enabled_with_claude_md_directory,
            true,
            false,
            0,
            false,
            Output::AtEnding(claude_md_path, "; ~/.claude/settings.json restored and hook removed; nothing else was removed.\n"),
        ),
        ("hook only", hook_with_claude_md_directory, true, false, 0, false, Output::AtEnding(claude_md_path, "; hook removed; nothing else was removed.\n")),
        ("harness step succeeds", enabled, true, true, 1, false, Output::Exact("  ✓ Removed harness-memory hook and settings.\n")),
        ("clean home", clean, true, true, 1, false, Output::Exact("")),
        ("targeted uninstall", enabled, false, true, 1, true, Output::Exact("")),
    ];
    let mut failures = Vec::new();
    for (name, setup, full_uninstall, succeeds, expected_calls, hook_kept, output) in rows {
        let scratch = tmp_home("teardown");
        let home: &Path = &scratch;
        setup(home);
        let settings_before = std::fs::read(settings_path(home)).ok();
        let calls = Cell::new(0u32);
        let hook_seen_in_removal = Cell::new(false);
        let mut out = Vec::new();
        let code = teardown(home, full_uninstall, &mut out, || {
            calls.set(calls.get() + 1);
            hook_seen_in_removal.set(std::fs::symlink_metadata(hook_path(home)).is_ok());
            ExitCode::SUCCESS
        });
        let expected_code = if succeeds { ExitCode::SUCCESS } else { ExitCode::FAILURE };
        if code != expected_code {
            failures.push(format!("{name}: exit {code:?}"));
        }
        if calls.get() != expected_calls {
            failures.push(format!("{name}: removal ran {} times", calls.get()));
        }
        if calls.get() > 0 && hook_seen_in_removal.get() != hook_kept {
            failures.push(format!("{name}: hook present during removal = {}", hook_seen_in_removal.get()));
        }
        if std::fs::symlink_metadata(hook_path(home)).is_ok() != hook_kept {
            failures.push(format!("{name}: hook present after teardown = {}", !hook_kept));
        }
        if !full_uninstall && std::fs::read(settings_path(home)).ok() != settings_before {
            failures.push(format!("{name}: settings changed"));
        }
        let text = String::from_utf8_lossy(&out).into_owned();
        let matches = match output {
            Output::Exact(expected) => text == expected,
            Output::At(path, rest) => text == format!("  ✗ harness-memory: {}{rest}", path(home).display()),
            Output::AtEnding(path, suffix) => {
                text.starts_with(&format!("  ✗ harness-memory: {}: ", path(home).display())) && text.ends_with(suffix)
            }
        };
        if !matches {
            failures.push(format!("{name}: output {text:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
