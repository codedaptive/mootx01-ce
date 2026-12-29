//! `adopt_before_catalog_open`: move a pre-catalog Windows base into the catalog's base.

use std::path::PathBuf;

use genius_locus_kit::EstateCatalog;
use genius_locus_kit_migrations::WindowsBaseAdoptionOutcome;

#[cfg(any(test, feature = "test-support"))]
use super::legacy_base_override::LEGACY_BASE_OVERRIDE;

fn legacy_base() -> Option<PathBuf> {
    #[cfg(any(test, feature = "test-support"))]
    if let Some(dir) = LEGACY_BASE_OVERRIDE.lock().unwrap_or_else(|p| p.into_inner()).clone() {
        return Some(dir);
    }
    genius_locus_kit_migrations::legacy_windows_base_directory()
}

/// Move a pre-catalog Windows base directory into the catalog's. Call this
/// before the command's first `EstateCatalog::open` or `open_selecting`.
///
/// A no-op on every non-Windows host and on every adopted machine, so the
/// call is unconditional and carries no command-specific reasoning.
///
/// Returns `Err(message)` when the capsule refused (both bases hold the same
/// child) or a rename failed. The message is ready to print and names what
/// the operator must do; the caller stops the command there, before the
/// catalog opens, because an estate the command cannot see is worse than a
/// command that will not start.
pub fn adopt_before_catalog_open() -> Result<(), String> {
    let Some(legacy) = legacy_base() else { return Ok(()) };
    if !genius_locus_kit_migrations::windows_base_adoption_pending(&legacy) {
        return Ok(());
    }
    let configuration = EstateCatalog::configuration_directory();
    match genius_locus_kit_migrations::run_windows_base_adoption(&legacy, &configuration) {
        Ok(WindowsBaseAdoptionOutcome::NothingToMove) => Ok(()),
        Ok(WindowsBaseAdoptionOutcome::Moved { entries }) => {
            println!(
                "  ✓ data directory: moved {} item(s) from {} into {}",
                entries.len(),
                legacy.display(),
                configuration.display()
            );
            Ok(())
        }
        Ok(WindowsBaseAdoptionOutcome::Refused { legacy, current }) => Err(format!(
            "mootx01: two copies of the same item and nothing was changed.\n  \
             old: {}\n  new: {}\n  Move or remove one of them, then run the command again.",
            legacy.display(),
            current.display()
        )),
        Err(e) => Err(format!(
            "mootx01: data directory adoption failed: {e}\n  \
             The old directory is still in place. Run the command again to resume."
        )),
    }
}
