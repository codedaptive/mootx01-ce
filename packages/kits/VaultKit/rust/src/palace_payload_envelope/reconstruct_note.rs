use super::{decode, EnvelopeDecodeError};
use crate::note_ir::NoteIR;
use std::collections::HashMap;

/// Reconstruct a full `NoteIR` from a fetched drawer's content. When no
/// envelope is present, a minimal note is built from the prose with
/// `stable_source_key = fallback_key`.
pub fn reconstruct_note(content: &str, fallback_key: &str) -> Result<NoteIR, EnvelopeDecodeError> {
    use crate::note_ir::Block;
    let decoded = decode(content)?;
    match decoded.payload {
        None => Ok(NoteIR::new(
            fallback_key,
            vec![Block::markdown(decoded.body)],
            HashMap::new(),
            Vec::new(),
            Vec::new(),
            "",
            None,
            None,
        )),
        Some(p) => {
            let mut note = NoteIR::with_moot_id(
                p.stable_source_key,
                vec![Block::markdown(decoded.body)],
                p.frontmatter,
                p.links,
                p.tags,
                p.original_path,
                p.origin_date,
                p.source,
                p.moot_id,
            );
            note.facts = p.facts;
            note.path_components = p.path_components;
            note.scope = p.scope;
            note.kind = p.kind;
            Ok(note)
        }
    }
}
