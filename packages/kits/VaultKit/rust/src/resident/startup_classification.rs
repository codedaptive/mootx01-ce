//! `StartupClassification`: what a startup import does with a note that has no
//! baseline.

use super::believed_drawer::believed_drawer;
use super::live_lineage_rows::live_lineage_rows;
use crate::note_ir::NoteIR;
use locus_kit::{adjectives::State, drawer::Drawer};
use uuid::Uuid;

/// The startup verdict for a note whose lineage has no baseline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartupClassification {
    /// Take the ordinary import path, which skips an unchanged body or applies
    /// a sensitivity raise.
    ImportNormally,
    /// The body matches a superseded row: wait for the startup export.
    AwaitExport,
}

impl StartupClassification {
    /// Classify a startup body by non-tombstoned row matches of `lineage`
    /// (S-35). Believed matches use ordinary import so sensitivity raises
    /// still apply; superseded matches await export; a body matching no row
    /// imports. With no usable stamp, `RestartDecision` follows this class:
    /// `AwaitExport` waits, `ImportNormally` imports.
    ///
    /// Rows with a tombstone timestamp or the tombstoned state are left out,
    /// as Swift's `VaultResidentService.startupClassification` leaves them out.
    pub fn of(note: &NoteIR, lineage: Uuid, drawers: &[Drawer]) -> Self {
        let rows: Vec<&Drawer> = live_lineage_rows(lineage, drawers).collect();
        let body = note.flattened_body();
        if believed_drawer(lineage, rows.iter().copied()).is_some_and(|row| row.content == body) {
            return Self::ImportNormally;
        }
        if rows.iter().any(|row| row.state() == State::Superseded && row.content == body) {
            return Self::AwaitExport;
        }
        Self::ImportNormally
    }
}
