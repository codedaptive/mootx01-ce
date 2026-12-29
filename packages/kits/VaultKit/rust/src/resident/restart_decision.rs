//! `RestartDecision`: what the resident startup import does with an exported
//! note it holds no baseline for (S-35, S-36).

use super::live_lineage_rows::live_lineage_rows;
use super::startup_classification::StartupClassification;
use crate::canonical_index::CanonicalIndex;
use crate::note_ir::NoteIR;
use crate::parse_hyphenated_uuid::parse_hyphenated_uuid;
use crate::vault_export_manifest::VaultExportManifest;
use crate::vault_export_manifest_entry::VaultExportManifestEntry;
use locus_kit::drawer::Drawer;
use uuid::Uuid;

/// The restart verdict on one startup note with no baseline, as Swift's
/// `ResidentRestartDecision`.
///
/// A manifest stamp is only compared: its row id against the id of the row the
/// estate believes for the note's lineage, its hash against the hash of the
/// file as just read. It never selects, writes or supersedes a row (S-545).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RestartDecision {
    /// Both sides changed: the estate version is kept and one conflict is recorded.
    Conflict,
    /// Only the vault changed, or S-35 imports the note: import it.
    ImportNote,
    /// Only the estate changed: skip the import; the export writes the estate version.
    AwaitExport,
    /// Neither side changed: nothing to do.
    Unchanged,
    /// No usable stamp and the body matches no row of the lineage: import it
    /// and record it with `BlockedVaultImportReason::ImportedWithoutStamp` (S-545).
    ImportWithoutStamp,
}

impl RestartDecision {
    /// Decide from the note's stamp, when there is a usable one, else from S-35's
    /// row rules.
    ///
    /// A stamp is usable when the manifest is at `SCHEMA_VERSION`, the path has an
    /// entry, the entry names a row and the lineage has a believed row. With one,
    /// the vault changed when `vault_text`'s SHA-256 differs from the stamp's, and
    /// the estate changed when the believed row is not the stamped row. Without
    /// one, an S-35 superseded-row match awaits export, a body matching no row of
    /// a lineage that has rows imports with a record, and anything else imports.
    pub fn decide(
        stamp: Option<&VaultExportManifestEntry>,
        manifest_version: Option<i64>,
        vault_text: &str,
        believed_row_id: Option<&str>,
        s35: StartupClassification,
        body_matches_no_row: bool,
    ) -> Self {
        let usable = stamp
            .filter(|_| manifest_version == Some(VaultExportManifest::SCHEMA_VERSION))
            .and_then(|stamp| Some((stamp, stamp.drawer_id.as_deref()?, believed_row_id?)));
        let Some((stamp, stamped_row_id, believed_row_id)) = usable else {
            if s35 == StartupClassification::AwaitExport {
                return Self::AwaitExport;
            }
            return if body_matches_no_row { Self::ImportWithoutStamp } else { Self::ImportNote };
        };
        let vault_changed = VaultExportManifestEntry::sha256_hex(vault_text) != stamp.sha256;
        let estate_changed = !same_row(believed_row_id, stamped_row_id);
        match (vault_changed, estate_changed) {
            (true, true) => Self::Conflict,
            (true, false) => Self::ImportNote,
            (false, true) => Self::AwaitExport,
            (false, false) => Self::Unchanged,
        }
    }

    /// Decide for a startup note whose path stamp may be in `manifest`, against
    /// the non-tombstoned rows of `lineage` in `drawers`. The stamp is the
    /// entry whose key is canonically equivalent to the note's path, found
    /// through `manifest_keys`, the index of `manifest`'s file keys.
    pub fn for_note(
        note: &NoteIR,
        lineage: Uuid,
        vault_text: &str,
        manifest: Option<&VaultExportManifest>,
        manifest_keys: &CanonicalIndex<'_>,
        drawers: &[Drawer],
    ) -> Self {
        let body = note.flattened_body();
        let mut rows = live_lineage_rows(lineage, drawers).peekable();
        let has_rows = rows.peek().is_some();
        let body_matches_no_row = has_rows && !rows.any(|row| row.content == body);
        Self::decide(
            manifest.and_then(|manifest| {
                manifest.files.get(manifest_keys.stored_key(&format!("{}.md", note.stable_source_key))?)
            }),
            manifest.and_then(|manifest| manifest.version),
            vault_text,
            Self::believed_row(lineage, drawers).map(|row| row.id.as_str()),
            StartupClassification::of(note, lineage, drawers),
            body_matches_no_row,
        )
    }

    /// The believed, non-tombstoned row of `lineage` among `drawers`, if there is one.
    pub fn believed_row(lineage: Uuid, drawers: &[Drawer]) -> Option<&Drawer> {
        live_lineage_rows(lineage, drawers).find(|row| row.is_currently_believed())
    }
}

/// Row ids are the same row when both parse as hyphenated UUIDs and are equal,
/// so letter case does not matter; otherwise the strings must be equal.
fn same_row(lhs: &str, rhs: &str) -> bool {
    match (parse_hyphenated_uuid(lhs), parse_hyphenated_uuid(rhs)) {
        (Some(left), Some(right)) => left == right,
        _ => lhs == rhs,
    }
}
