use super::*;

pub(super) fn install_hook_script(hook_path: &Path, binary_path: &str) -> Result<(), String> {
    if let Some(dir) = hook_path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("create hooks dir: {e}"))?;
    }
    fs::write(hook_path, hook_script_content(binary_path).as_bytes())
        .map_err(|e| format!("write hook script: {e}"))?;

    // Make executable on Unix.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(hook_path)
            .map_err(|e| format!("hook metadata: {e}"))?
            .permissions();
        perms.set_mode(0o755);
        fs::set_permissions(hook_path, perms)
            .map_err(|e| format!("chmod hook: {e}"))?;
    }

    Ok(())
}
