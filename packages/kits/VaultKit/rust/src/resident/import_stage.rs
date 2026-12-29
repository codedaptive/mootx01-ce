//! `ImportStage`: where an import cycle stops for the service's import hook.

/// A point inside an import cycle at which the service's import hook runs,
/// so a test can park the import there (Swift `VaultResidentService.ImportStage`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportStage {
    /// Before the import reads the estate's drawers carrying the changed
    /// notes' lineages.
    BeforeLineageLookup,
    /// Before the import writes the notes that survived the inbound screen.
    BeforeImport,
}
