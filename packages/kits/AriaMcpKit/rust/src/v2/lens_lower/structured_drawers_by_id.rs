//! Dense-row hydration of ranked drawer ids.

use std::collections::BTreeMap;

use locus_kit::filter::RecallFrame;

use super::{drawer_fill, structured_drawers_by_id_key_in_frame, DrawerFill};

/// Dense-row hydration helper for the v2 lens lower.  Returns a
/// `DrawerFill` verdict for every drawer in `ids` that passes the adjective
/// ceiling; drawers absent from the admissible set are not in the map at all.
///
/// Two independent sensitivity axes are checked:
///
/// 1. Adjective ceiling: `BitmapEvaluator::insert_defaults` injects
///    `SensitivityAtMost(Elevated)` whenever the chain carries no sensitivity
///    filter of its own, which is a wider condition than an empty chain.  That
///    ceiling checks ADJECTIVE bits 6-11, so adjective-restricted and
///    adjective-secret drawers never enter `f.admissible`.
///
/// 2. Provenance classification (`drawer_fill`, LocusKit's fail-closed
///    decode): `DrawerFill::Admissible` for raw 0/16; `DrawerFill::Restricted`
///    for raw 32; `DrawerFill::Secret` for raw 48 and every undeclared raw.
///    Every call site (keystones, trust-synthesis, partial-cue and the
///    windowed reads) shares this single enforcement point; each call site
///    applies its own display convention.
///
/// No display convention is applied here: `raw_subject` is `None` when absent,
/// and `raw_content` remains raw. Keystones, trust-synthesis, and partial-cue
/// all pass admissible content to the shared helper, which normalises first,
/// keeps the first sentence, then cuts at 120 grapheme clusters.
pub(super) fn structured_drawers_by_id(
    coord: &genius_locus_kit::coordinator::EstateCoordinator,
    handle: &genius_locus_kit::handle::EstateHandle,
    ids: &[String],
) -> BTreeMap<String, DrawerFill> {
    structured_drawers_by_id_key_in_frame(coord, handle, ids, &RecallFrame::new(vec![]), drawer_fill)
}
