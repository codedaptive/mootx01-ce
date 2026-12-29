//! `inbound_lineage_ids`: the lineages an inbound note's import can write.

use crate::drawer_mapping::DrawerMapping;
use crate::note_ir::NoteIR;
use crate::parse_hyphenated_uuid::parse_hyphenated_uuid;
use std::collections::HashSet;
use uuid::Uuid;

/// Both lineages the mapping can write for `note`: the stable-source-key
/// lineage (the fallback used when an explicit claim is rejected) and the
/// explicit identity, `note.moot_id` or else a frontmatter `moot_id`.
///
/// The frontmatter id is read as `DrawerMapping`'s identity resolution reads
/// it: only the hyphenated UUID form, as Swift's `UUID(uuidString:)` (S-567).
/// Any other spelling names no explicit lineage.
pub fn inbound_lineage_ids(note: &NoteIR) -> HashSet<Uuid> {
    let explicit = note
        .moot_id
        .or_else(|| note.frontmatter.get("moot_id").and_then(|value| parse_hyphenated_uuid(value)));
    std::iter::once(DrawerMapping::lineage_id(&note.stable_source_key)).chain(explicit).collect()
}
