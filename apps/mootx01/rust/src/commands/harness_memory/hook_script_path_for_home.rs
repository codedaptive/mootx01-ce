use super::*;

pub(super) fn hook_script_path_for_home(home: &Path) -> PathBuf {
    #[cfg(target_os = "windows")]
    { home.join(".mootx01").join("hooks").join("capture-harness-memory.bat") }
    #[cfg(not(target_os = "windows"))]
    { home.join(".mootx01").join("hooks").join("capture-harness-memory.sh") }
}
