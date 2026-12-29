//! GeniusLocusKit's mapping of `DrawerStore::draw_audit_stamp`. Every stamp
//! GLK gives the audit entries it appends itself (grant lifecycle and
//! sensitivity audit) is drawn from the estate's DrawerStore generator, so
//! those entries share the store's write clock and entries in one millisecond
//! stay distinct (SUBSTRATETYPES_SPEC I-28).
//! An exhausted generator is passed up as GeniusLocusKit's own
//! `GeniusLocusKitError::CounterExhausted`, as `brain/send_stamp.rs` does (R-295).

use locus_kit::drawer_store::DrawerStore;
use locus_kit::error::LocusKitError;
use substrate_types::hlc::HLC;

use crate::GeniusLocusKitError;

/// Draws one audit stamp from `store` at `now_ms`. Returns
/// `Err(GeniusLocusKitError::CounterExhausted)`, with nothing drawn, when the
/// generator is exhausted; any other store error (a poisoned lock, a store that
/// does not implement the draw) is `UnderlyingEstateFailure` with its text.
pub(crate) fn draw_estate_audit_stamp(
    store: &dyn DrawerStore,
    now_ms: i64,
) -> Result<HLC, GeniusLocusKitError> {
    store.draw_audit_stamp(now_ms).map_err(|e| match e {
        LocusKitError::HlcCounterExhausted => GeniusLocusKitError::CounterExhausted,
        other => GeniusLocusKitError::UnderlyingEstateFailure { reason: other.to_string() },
    })
}
