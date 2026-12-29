use super::mem_palace_import_limits::MemPalaceImportLimits;

/// Reads one whole MemPalace palace (all three stores) into `NoteIR`.
/// Import-only; see `from_ir`.
#[derive(Debug, Clone)]
pub struct MemPalaceChromaAdapter {
    /// Name of the ChromaDB collection holding drawer chunks.
    pub drawers_collection: String,

    /// Name of the ChromaDB collection holding closet summaries.
    pub closets_collection: String,

    /// The ceilings this adapter enforces on an untrusted palace root.
    /// Configurable so a caller with a known-good oversized palace can
    /// raise them deliberately, and so the limits are testable without
    /// building a twenty-million-row fixture.
    pub limits: MemPalaceImportLimits,
}

impl Default for MemPalaceChromaAdapter {
    fn default() -> Self {
        Self {
            drawers_collection: "mempalace_drawers".to_owned(),
            closets_collection: "mempalace_closets".to_owned(),
            limits: MemPalaceImportLimits::default(),
        }
    }
}

impl MemPalaceChromaAdapter {
    /// Construct with the standard MemPalace collection names.
    pub fn new() -> Self {
        Self::default()
    }
}
