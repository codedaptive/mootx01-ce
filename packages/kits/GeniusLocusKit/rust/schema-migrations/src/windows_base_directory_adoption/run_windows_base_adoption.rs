use std::fs;
use std::path::Path;

use super::children::children;
use super::{WindowsBaseAdoptionError, WindowsBaseAdoptionOutcome};

pub fn run_windows_base_adoption(
    legacy_base: &Path,
    configuration_directory: &Path,
) -> Result<WindowsBaseAdoptionOutcome, WindowsBaseAdoptionError> {
    let entries = match children(legacy_base) {
        Some(entries) if !entries.is_empty() => entries,
        _ => return Ok(WindowsBaseAdoptionOutcome::NothingToMove),
    };

    for name in &entries {
        let destination = configuration_directory.join(name);
        if destination.exists() {
            return Ok(WindowsBaseAdoptionOutcome::Refused {
                legacy: legacy_base.join(name),
                current: destination,
            });
        }
    }

    fs::create_dir_all(configuration_directory)?;
    let mut moved = Vec::with_capacity(entries.len());
    for name in entries {
        fs::rename(legacy_base.join(&name), configuration_directory.join(&name))?;
        moved.push(name);
    }
    let _ = fs::remove_dir(legacy_base);
    Ok(WindowsBaseAdoptionOutcome::Moved { entries: moved })
}
