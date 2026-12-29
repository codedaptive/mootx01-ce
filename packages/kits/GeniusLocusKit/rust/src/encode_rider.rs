//! The Corpus encode rider: the work that follows each drain unit's encode, run from the
//! engine's `on_encoded` callback. For the unit's drawers it (1) rolls up their rooms,
//! coalesced across the burst, (2) writes their structural fingerprint lane entries and
//! folds them into the container centroids, and (3) appends one encode-completion
//! audit marker. Every step is best-effort: a failed rollup, lane write, fold or marker is
//! logged; a drawer whose row cannot be read is left out of the lane, and the rollup's
//! pending-flag writes are not checked. The drawer rows and the corpus index are durable,
//! and a failed step is repeated on the drawer's next encode.
//! The lane, the fold and the marker all carry `encode_completed_at_ms`, the encode-end
//! instant the callback delivers.

mod centroid_fold;
mod run_encode_rider;

pub(crate) use centroid_fold::CentroidFold;
pub(crate) use run_encode_rider::run_encode_rider;
