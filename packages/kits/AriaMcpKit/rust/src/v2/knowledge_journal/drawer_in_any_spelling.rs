//! `drawer_in_any_spelling`: the drawer whose stored id is any spelling of an id.

use locus_kit::drawer::Drawer;
use locus_kit::id_binding::text_id_spellings;

/// The drawer whose stored id is `id` in any of its spellings
/// (`locus_kit::id_binding::text_id_spellings`: the text as given, then for UUID
/// text its uppercase and lowercase forms), or `None` when no row matches. A
/// read error is returned, never read as an absent row.
pub(crate) fn drawer_in_any_spelling(estate:&locus_kit::estate::Estate,id:&str)->Result<Option<Drawer>,locus_kit::error::LocusKitError> {
    for spelling in text_id_spellings(id) {
        if let Some(drawer)=estate.drawer_by_id(&spelling)? {return Ok(Some(drawer));}
    }
    Ok(None)
}
