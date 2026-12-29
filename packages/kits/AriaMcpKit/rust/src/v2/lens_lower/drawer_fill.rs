//! The V2 provenance classification every lens surface hydrates through.

use locus_kit::drawer::Drawer;
use locus_kit::provenance::Sensitivity;

use super::DrawerFill;

/// V2 provenance classification of one admitted drawer. The adjective ceiling
/// already excludes adjective-restricted drawers from the admissible set, but
/// the provenance axis is independent: its tier is LocusKit's fail-closed
/// decode, which reads an undeclared raw as Secret. Every lens surface
/// classifies here, so real subject and body never reach the wire outside the
/// admissible arm, while partial-cue can emit the matching sensitivity marker.
pub(super) fn drawer_fill(d: &Drawer) -> DrawerFill {
    match Sensitivity::from_provenance_fail_closed(d.provenance) {
        Sensitivity::Normal | Sensitivity::Elevated => DrawerFill::Admissible {
            raw_subject: d.subject.clone(),
            // Preserve raw content here. Every lens surface passes it to
            // truncate_first_sentence, which normalises, keeps the first
            // sentence, then cuts at 120 grapheme clusters.
            raw_content: d.content.to_owned(),
            event_time: crate::result_composer::iso8601_flex(d.event_time),
        },
        Sensitivity::Restricted => DrawerFill::Restricted,
        Sensitivity::Secret => DrawerFill::Secret,
    }
}
