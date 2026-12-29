use lattice_lib::{Fdc, FdcContentKind};

use crate::anchor_from_encoded::anchor_from_encoded;
use crate::Anchor;

/// Content-aware non-recording lookup used by capture and recalculation.
/// `FdcContentKind::Code` content is classified by its kind, not its words:
/// non-empty input anchors at FDC `005`, with a language Q-ID when language
/// detection is decisive. `FdcContentKind::Text` gives the same anchor as
/// `lookup`.
pub fn lookup_no_record_with_kind(term: &str, content_kind: FdcContentKind) -> Anchor {
    if !Fdc::is_available() {
        panic!(
            "eidetic_lib: FDC artifacts failed to load — \
             build/configuration error. The bundled canon is missing \
             from this binary. No anchor can be produced. Fix the build."
        );
    }
    anchor_from_encoded(
        Fdc::encode_anchor_for_content_no_record(term, content_kind),
        Fdc::data_version(),
    )
}
