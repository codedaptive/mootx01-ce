//! `ConflictDecision`: what the resident import does with one screened note.

use super::{
    believed_drawer::believed_drawer, inbound_lineage_ids::inbound_lineage_ids, is_vault_fenced::is_vault_fenced,
    resident_baselines::ResidentBaselines, synced_note::SyncedNote,
};
use crate::note_ir::NoteIR;
use locus_kit::drawer::Drawer;
use uuid::Uuid;

/// The verdict on one screened note. The decision only names the outcome: the
/// caller records the conflict, stores the new baseline or stale text, and runs
/// the write-back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConflictDecision {
    /// Not imported: unchanged text at its synced path, or unchanged text at a
    /// stale path whose lineage has a believed drawer.
    Skip,
    /// An edit at a path an export moved `lineage` away from. Not imported; the
    /// caller records the conflict against `estate_content` and the new text as
    /// the path's stale text.
    StalePathConflict { lineage: Uuid, estate_content: String },
    /// The estate body changed since agreement, and so did the vault side:
    /// the text at the synced path changed, or the note is at a path that is
    /// not its synced path and holds no stale text (a human rename or copy
    /// keeping its moot_id). From `ConflictDecision::at_restart`, a startup
    /// note with no baseline whose usable stamp shows both its file and its
    /// believed row changed. Not imported; the caller records the conflict
    /// and sets `baseline`.
    /// `write_back` is true when the believed drawer may cross the export
    /// privacy fence.
    DoubleChange { lineage: Uuid, estate_content: String, baseline: SyncedNote, write_back: bool },
    /// A startup note with no baseline whose estate side alone changed, or
    /// whose body matches a superseded row: wait for the startup export. Only
    /// `ConflictDecision::at_restart` gives it.
    AwaitExport,
    /// Import the note.
    Import,
    /// Import the note, and record it as imported without a usable stamp
    /// (S-545). Only `ConflictDecision::at_restart` gives it.
    ImportWithoutStamp,
}

impl ConflictDecision {
    /// Decide what to do with `note`, whose vault file reads `text`. A note
    /// with no baseline imports; the resident import decides a startup note
    /// with no baseline through `at_restart` instead (S-35, S-36).
    ///
    /// The lineage checked is the one synced at the note's path, else one
    /// synced at another path, such as the moot_id after a human rename or
    /// copy. Only a path an export moved the lineage away from is stale; a new
    /// path alone is no conflict.
    pub fn decide(note: &NoteIR, text: &str, baselines: &ResidentBaselines, drawers: &[Drawer]) -> Self {
        match Self::synced_baseline(note, baselines) {
            Some((lineage, synced)) => {
                let path = format!("{}.md", note.stable_source_key);
                Self::against_baseline(&path, text, baselines, drawers, lineage, synced)
            }
            None => Self::Import,
        }
    }

    /// The lineage `decide` checks `note` against and its baseline, or `None`
    /// when the note has no baseline.
    pub fn synced_baseline<'a>(note: &NoteIR, baselines: &'a ResidentBaselines) -> Option<(Uuid, &'a SyncedNote)> {
        let path = format!("{}.md", note.stable_source_key);
        let lineage = baselines.lineage_for(&inbound_lineage_ids(note), &path)?;
        Some((lineage, baselines.synced(lineage)?))
    }

    fn against_baseline(
        path: &str,
        text: &str,
        baselines: &ResidentBaselines,
        drawers: &[Drawer],
        lineage: Uuid,
        synced: &SyncedNote,
    ) -> Self {
        let drawer = believed_drawer(lineage, drawers);
        if synced.vault_path != path {
            if let (Some(stale), Some(drawer)) = (baselines.stale_text(path), drawer) {
                // A file left behind when an export moved the lineage never
                // imports. Its last agreed or contested text is not another event.
                if text == stale {
                    return Self::Skip;
                }
                return Self::StalePathConflict { lineage, estate_content: drawer.content.clone() };
            }
        } else if text == synced.vault_text {
            return Self::Skip;
        }
        match drawer.filter(|drawer| drawer.content != synced.estate_content) {
            // The baseline estate body advances, so a fenced, deferred or failed
            // write-back cannot record it again. The vault text advances only at
            // the synced path: a new path keeps the synced path and text,
            // because only an export moves the path.
            Some(drawer) => Self::DoubleChange {
                lineage,
                estate_content: drawer.content.clone(),
                baseline: SyncedNote {
                    estate_content: drawer.content.clone(),
                    vault_path: synced.vault_path.clone(),
                    vault_text: if synced.vault_path == path { text.to_owned() } else { synced.vault_text.clone() },
                },
                write_back: !is_vault_fenced(drawer.exportability()),
            },
            None => Self::Import,
        }
    }
}
