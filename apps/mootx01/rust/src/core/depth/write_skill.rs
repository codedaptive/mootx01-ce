//! `write_skill`: Mode 2, write the canonical SKILL.md to the host's skill path.

use std::path::Path;

use super::backup_existing::backup_existing;
use super::{expand_tilde, DepthOutcome, InstallBundle, InstallMapHost};

/// Mode 2: write the embedded canonical SKILL.md to the host's skillUserPath.
pub(super) fn write_skill(
    host: &InstallMapHost,
    bundle: &InstallBundle,
    home: &Path,
) -> std::io::Result<DepthOutcome> {
    let dest = expand_tilde(&host.skill_user_path, home);
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)?;
    }
    backup_existing(&dest)?;
    std::fs::write(&dest, bundle.skill_markdown_for_host(&host.id))?;
    Ok(DepthOutcome::Skills(dest.display().to_string()))
}
