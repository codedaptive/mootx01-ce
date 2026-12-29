use locus_kit::estate::Estate;
use locus_kit::estate_types::EstateError;

use super::ROOM_ROLLUP_PENDING_META_KEY;

pub(crate) fn root_rebuild_meta_pending(estate: &Estate) -> Result<bool, EstateError> {
    estate.meta(ROOM_ROLLUP_PENDING_META_KEY).map(|pending| pending.as_deref() == Some("1"))
}
