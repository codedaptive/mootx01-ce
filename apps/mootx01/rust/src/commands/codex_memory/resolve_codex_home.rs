use super::*;

/// Resolve CODEX_HOME: $CODEX_HOME env override, else ~/.codex.
pub(super) fn resolve_codex_home(home: &Path) -> PathBuf {
    if let Ok(v) = std::env::var("CODEX_HOME") {
        if !v.is_empty() {
            return PathBuf::from(v);
        }
    }
    home.join(".codex")
}
