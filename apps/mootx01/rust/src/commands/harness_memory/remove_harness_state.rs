use super::*;

pub fn remove_harness_state(home: &Path) -> Result<bool, HarnessStepFailure> {
    let claude_dir = home.join(".claude");
    let settings_path = claude_dir.join("settings.json");
    let hook_path = hook_script_path_for_home(home);
    let harness_was_active = hook_path.exists();
    let settings_failure = |reason: String| HarnessStepFailure {
        path: settings_path.display().to_string(),
        reason,
        settings_restored: false,
        hook_removed: false,
    };

    let current = if settings_path.exists() {
        let bytes = fs::read(&settings_path).map_err(|e| settings_failure(e.to_string()))?;
        parse_settings(&bytes).map_err(settings_failure)?
    } else {
        json!({})
    };

    disable_steps(&settings_path, &claude_dir, &hook_path, current, &mut |_| {})?;
    Ok(harness_was_active)
}
