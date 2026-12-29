//! commands/models/status_lines.rs — the installed packages, one `mootx01 status` line each.

use std::path::Path;

use model_runtime_kit::InstalledModelPackage;

use super::KEPT_PREFIX;

/// The installed packages under `settings_dir`, one line each with its
/// weights ID, for `mootx01 status`. A directory whose record does not read
/// says so.
pub fn status_lines(settings_dir: &Path) -> Vec<String> {
    let models = moot_product_identity::installed_share::configured_models_dir(settings_dir);
    let mut names: Vec<String> = std::fs::read_dir(&models).map(|entries| entries.filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| !n.starts_with('.') || n.starts_with(KEPT_PREFIX)).collect()).unwrap_or_default();
    names.sort();
    let mut lines = Vec::new();
    for name in names {
        if name.starts_with(KEPT_PREFIX) {
            // An earlier package a failed install could not restore: shown so its bytes are not lost from view.
            let id = InstalledModelPackage::read(&models.join(&name)).ok().flatten()
                .map(|record| format!("{} (weights {})", record.id, record.weights_id)).unwrap_or_else(|| "an unreadable package".into());
            lines.push(format!("  {name}: earlier package {id} kept after a failed install; move it back or remove it"));
            continue;
        }
        match InstalledModelPackage::read(&models.join(&name)) {
            Ok(Some(record)) => lines.push(format!("  {} ({}, {}): weights {}", record.id, record.kind, record.runtime, record.weights_id)),
            Ok(None) => {}
            Err(reason) => lines.push(format!("  {name}: unreadable install record ({reason})")),
        }
    }
    lines
}
