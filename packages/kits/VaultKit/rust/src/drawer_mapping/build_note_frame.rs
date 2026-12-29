use super::DrawerMapping;
use crate::note_ir::NoteIR;
use locus_kit::{adjectives::AdjectiveSensitivity, frames::CaptureFrame};
use uuid::Uuid;

impl DrawerMapping {
    // MARK: - Batch helpers

    /// Apply import guards and build a `CaptureFrame` for `note` without
    /// calling `capture`. Returns `None` (with `report` counters updated
    /// for the skip) when any guard fires. The caller increments
    /// `drawers_written`/`drawers_updated` on a non-`None` return.
    pub fn build_note_frame(
        &self,
        note: &NoteIR,
        existing_lineage_ids: &std::collections::HashSet<Uuid>,
        existing_sensitivity_by_lineage: &std::collections::HashMap<Uuid, AdjectiveSensitivity>,
        tombstoned_lineage_ids: &std::collections::HashSet<Uuid>,
        existing_content_by_lineage: &std::collections::HashMap<Uuid, String>,
        existing_stable_source_key_by_lineage: &std::collections::HashMap<Uuid, String>,
        items_skipped: &mut usize,
        drawers_skipped_unchanged: &mut usize,
        drawers_skipped_tombstoned: &mut usize,
    ) -> Option<(CaptureFrame, bool /* is_update */, bool /* classified */)> {
        let content = note.flattened_body();
        if content.is_empty() {
            *items_skipped += 1;
            return None;
        }
        let (mut frame, classified) = self.make_capture_frame(note, &content);

        // Security: moot_id lineage-hijack guard. A crafted `moot_id` in
        // imported frontmatter can claim an existing in-estate lineage, causing
        // an imported note to overwrite another note's content.
        //
        // WHAT THIS DEFENDS: a note arriving at a path OTHER than the claimed
        // lineage's expected export path, with changed content, is refiled
        // under its own FNV lineage; the claimed drawer is untouched.
        //
        // WHAT IT DOES NOT DEFEND: a note at the claimed lineage's OWN expected
        // export path is accepted as an update regardless of content. That case
        // is indistinguishable from the legitimate round-trip this feature
        // exists to support (export → edit in Obsidian → re-import): both
        // produce the identical artifact — a changed file at the exported path
        // carrying the exported moot_id. Same-path spoofing is therefore NOT
        // covered, and no discriminator over the file can cover it without
        // breaking the round-trip. Both halves of this boundary are pinned by
        // `rust/tests/integration/lineage_guard.rs`.
        //
        // The recorded key compared below is RECOMPUTED from current estate
        // wing/room/slug on every import (see VaultBridge::existing_drawer_state).
        // It is not persisted or authenticated provenance. The vault tree is
        // attacker-controlled input, and nothing inside it — including
        // `.moot/export-manifest.json` — is an authentication anchor: whoever
        // can plant a note can plant a manifest.
        //
        // Fires when (1) the claimed UUID targets an existing lineage, (2) the
        // note's vault path is FOREIGN to the claimed lineage (path does not
        // match the recorded export path; FNV fallback when no export path is
        // recorded), AND (3) the incoming body DIFFERS (trimmed) from the
        // estate's content for that lineage. Condition 3 allows sensitivity-only
        // upgrades on unchanged content.
        let fnv_lineage = Self::lineage_id(note.stable_source_key.as_str());
        if let Some(claimed_id) = frame.lineage_id {
            let content_differs = existing_content_by_lineage
                .get(&claimed_id)
                .map(|ec| ec.trim() != content.trim())
                .unwrap_or(false); // new lineage (not in estate) → not a hijack
            if existing_lineage_ids.contains(&claimed_id) && content_differs {
                let is_path_foreign = match existing_stable_source_key_by_lineage.get(&claimed_id) {
                    Some(recorded_key) => recorded_key.as_str() != note.stable_source_key.as_str(),
                    None => claimed_id != fnv_lineage,
                };
                if is_path_foreign {
                    frame.lineage_id = Some(fnv_lineage);
                }
            }
        }

        let lineage = frame.lineage_id.unwrap_or(fnv_lineage);

        if tombstoned_lineage_ids.contains(&lineage) {
            *drawers_skipped_tombstoned += 1;
            return None;
        }

        let is_update = existing_lineage_ids.contains(&lineage);
        let is_sensitivity_upgrade = existing_sensitivity_by_lineage
            .get(&lineage)
            .map(|existing_tier| frame.sensitivity.raw_value() > existing_tier.raw_value())
            .unwrap_or(false);
        if is_update && !is_sensitivity_upgrade {
            if let Some(existing_content) = existing_content_by_lineage.get(&lineage) {
                if existing_content.as_str() == content.as_str() {
                    *drawers_skipped_unchanged += 1;
                    return None;
                }
            }
        }
        if let Some(existing_tier) = existing_sensitivity_by_lineage.get(&lineage) {
            if existing_tier.raw_value() > frame.sensitivity.raw_value() {
                frame.sensitivity = *existing_tier;
            }
        }
        Some((frame, is_update, classified))
    }
}
