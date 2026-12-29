//! `VaultBridge::record_dropped_fields`: zero-loss accounting (C-13).

use super::{ImportReport, VaultBridge};

impl VaultBridge {
    pub(super) fn record_dropped_fields(_note: &crate::note_ir::NoteIR, _report: &mut ImportReport) {
        // All fields now land in substrate — nothing to record for the current
        // mapping. See doc comment above for the complete field disposition.
    }
}
