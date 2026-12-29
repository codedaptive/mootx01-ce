//! commands/models/normalize_modes.rs — give an extracted tree readable, removable modes.

use std::path::Path;

/// Give every directory under `root` mode 0755 and every file 0644 (unix), so
/// the tree can be read, verified and removed whatever modes its archive
/// carried. Symlinks are not followed (the member checks refuse them anyway).
pub fn normalize_modes(root: &Path) -> Result<(), String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fn walk(path: &Path) -> Result<(), String> {
            let metadata = std::fs::symlink_metadata(path).map_err(|e| format!("{}: {e}", path.display()))?;
            if metadata.is_dir() {
                std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).map_err(|e| format!("{}: {e}", path.display()))?;
                for entry in std::fs::read_dir(path).map_err(|e| format!("{}: {e}", path.display()))? {
                    walk(&entry.map_err(|e| e.to_string())?.path())?;
                }
            } else if metadata.is_file() {
                std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o644)).map_err(|e| format!("{}: {e}", path.display()))?;
            }
            Ok(())
        }
        walk(root)
    }
    #[cfg(not(unix))]
    { let _ = root; Ok(()) }
}
