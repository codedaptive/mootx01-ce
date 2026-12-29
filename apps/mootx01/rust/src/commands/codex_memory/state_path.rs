use super::*;

pub(super) fn state_path(session_id: &str) -> PathBuf {
    let safe: String = session_id.chars().take(120).map(|c| {
        if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' }
    }).collect();
    home_dir().join(".mootx01").join("codex-memory").join("sessions")
        .join(format!("{}.json", if safe.is_empty() { "unknown" } else { &safe }))
}
