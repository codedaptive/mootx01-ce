//! `marked_survivors`: the resident inbound screen on a note's own frontmatter
//! marks (VAULTKIT_SPEC § 6, Automated mode).

use crate::drawer_mapping::DrawerMapping;
use crate::note_ir::NoteIR;
use locus_kit::adjectives::{AdjectiveExportability, AdjectiveSensitivity};

/// The notes that pass the screen, in their input order. The screen rejects a
/// note with a mis-cased `sensitivity` or `exportability` key, a private or
/// unrecognised exportability label, or a restricted, secret or unrecognised
/// sensitivity label; an empty label is no mark.
///
/// A rejection is not logged: vault-kit has no logging dependency (the Swift
/// port logs a private notice per rejected note).
pub fn marked_survivors(notes: &[NoteIR]) -> Vec<NoteIR> {
    notes.iter().filter(|note| passes(note)).cloned().collect()
}

fn passes(note: &NoteIR) -> bool {
    let miscased = note.frontmatter.keys().any(|key| {
        let lower = key.to_lowercase();
        (key != "sensitivity" && lower == "sensitivity")
            || (key != "exportability" && lower == "exportability")
    });
    if miscased {
        return false;
    }
    if let Some(label) = note.frontmatter.get("exportability").filter(|l| !l.is_empty()) {
        if matches!(
            DrawerMapping::exportability_from_label(label),
            None | Some(AdjectiveExportability::Private)
        ) {
            return false;
        }
    }
    match note.frontmatter.get("sensitivity").filter(|l| !l.is_empty()) {
        Some(label) => !matches!(
            DrawerMapping::sensitivity_from_label(label),
            None | Some(AdjectiveSensitivity::Restricted | AdjectiveSensitivity::Secret)
        ),
        None => true,
    }
}
