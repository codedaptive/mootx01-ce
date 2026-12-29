use super::*;

pub(super) fn disable_steps(
    settings_path: &Path,
    claude_dir: &Path,
    hook_path: &Path,
    current: Value,
    after_step: &mut dyn FnMut(HarnessStep),
) -> Result<(), HarnessStepFailure> {
    let fail = |path: &Path, reason: String, settings_restored: bool, hook_removed: bool| HarnessStepFailure {
        path: path.display().to_string(),
        reason,
        settings_restored,
        hook_removed,
    };

    let settings_restored = restore_settings(settings_path, hook_path, current)
        .map_err(|e| fail(settings_path, e, false, false))?;
    after_step(HarnessStep::Settings);

    let hook_removed = remove_hook(hook_path).map_err(|e| fail(hook_path, e, settings_restored, false))?;
    after_step(HarnessStep::Hook);

    let claude_md = claude_dir.join("CLAUDE.md");
    remove_claude_md_sentinel(&claude_md)
        .map_err(|e| fail(&claude_md, e.to_string(), settings_restored, hook_removed))?;
    after_step(HarnessStep::ClaudeMd);
    Ok(())
}

fn restore_settings(settings_path: &Path, hook_path: &Path, current: Value) -> Result<bool, String> {
    let updated = unmerge_settings(current.clone(), &hook_path.to_string_lossy());
    if updated == current {
        return Ok(false);
    }
    if settings_path.exists() {
        backup_settings(settings_path)?;
    }
    write_settings(settings_path, &updated)?;
    Ok(true)
}

fn remove_hook(hook_path: &Path) -> Result<bool, String> {
    if hook_path.is_dir() {
        return Err("a directory, not the hook script mootx01 placed".to_string());
    }
    if !hook_path.exists() {
        return Ok(false);
    }
    fs::remove_file(hook_path).map_err(|e| e.to_string())?;
    Ok(true)
}

fn remove_claude_md_sentinel(claude_md: &Path) -> io::Result<()> {
    if !claude_md.exists() {
        return Ok(());
    }
    let content = fs::read_to_string(claude_md)?;
    let stripped = remove_sentinel(&content);
    if stripped == content {
        return Ok(());
    }
    fs::write(claude_md, stripped.as_bytes())
}
