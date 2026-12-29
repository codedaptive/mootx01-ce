use super::*;

pub(super) fn write_chronicle_index(path: &Path, index: &ChronicleIndex) {
    let Some(dir) = path.parent() else { return };
    if fs::create_dir_all(dir).is_err() { return; }
    let Ok(data) = serde_json::to_vec_pretty(index) else { return };
    // Write to a sibling temp file then rename for atomic replacement.
    let tmp = path.with_extension("json.tmp");
    if fs::write(&tmp, &data).is_err() { return; }
    #[cfg(unix)] {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600));
    }
    let _ = fs::rename(&tmp, path);
}
