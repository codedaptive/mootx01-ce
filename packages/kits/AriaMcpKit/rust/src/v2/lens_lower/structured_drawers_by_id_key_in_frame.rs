//! Frame-preserving hydration keyed by `id_key` over every storage spelling.

use std::collections::BTreeMap;

use locus_kit::drawer::Drawer;
use locus_kit::filter::RecallFrame;
use locus_kit::id_binding::{id_key, texts_id_spellings};

use super::structured_drawers_by_id_in_frame;

/// `structured_drawers_by_id_in_frame` over every storage spelling of `ids`
/// (`locus_kit::id_binding::texts_id_spellings`), keyed by
/// `locus_kit::id_binding::id_key`: a row is found whichever port's spelling
/// it is stored in, and is looked up by the `id_key` of any spelling of its id.
/// When admitted copies share a key, retain the lexicographically first stored
/// id, matching Swift's `byLocusKey`; read order cannot change the selected fill.
pub(super) fn structured_drawers_by_id_key_in_frame<T>(
    coord: &genius_locus_kit::coordinator::EstateCoordinator,
    handle: &genius_locus_kit::handle::EstateHandle,
    ids: &[String],
    frame: &RecallFrame,
    project: fn(&Drawer) -> T,
) -> BTreeMap<String, T> {
    let mut keyed = BTreeMap::new();
    for (id, fill) in structured_drawers_by_id_in_frame(coord, handle, &texts_id_spellings(ids), frame, project) {
        keyed.entry(id_key(&id)).or_insert(fill);
    }
    keyed
}
