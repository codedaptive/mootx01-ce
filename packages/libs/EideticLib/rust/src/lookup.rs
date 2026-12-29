use lattice_lib::Fdc;

use crate::anchor_from_encoded::anchor_from_encoded;
use crate::Anchor;

/// Looks up the lattice anchor for a term. Deterministic against
/// lattice_lib's pinned FDC artifacts.
///
/// The term is canonicalized to a concept bag and matched to an FDC code
/// by `Fdc::encode_anchor`. The bag's dominant Wikidata Q-ID is carried as
/// the anchor concept. No network is consulted.
///
/// Panics if the bundled artifacts fail to load. That is a build or
/// configuration error. The function panics instead of returning a
/// placeholder anchor, because a placeholder would be a fabricated identity.
pub fn lookup(term: &str) -> Anchor {
    lookup_with_encoder(term, Fdc::encode_anchor)
}

fn lookup_with_encoder(
    term: &str,
    encode: fn(&str) -> (Option<String>, Option<String>),
) -> Anchor {
    if !Fdc::is_available() {
        panic!(
            "eidetic_lib: FDC artifacts failed to load — \
             build/configuration error. The bundled canon is missing \
             from this binary. No anchor can be produced. Fix the build."
        );
    }

    anchor_from_encoded(encode(term), Fdc::data_version())
}
