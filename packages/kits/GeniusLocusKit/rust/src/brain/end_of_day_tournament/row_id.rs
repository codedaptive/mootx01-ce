// brain/end_of_day_tournament/row_id.rs — the estimator row id shared by the
// contest grouping and the rating fold.

use substrate_ml::bradley_terry::RowId;
use uuid::Uuid;

/// Estimator row id for a drawer UUID: the UUID's 128-bit value.
pub(super) fn row_id(id: Uuid) -> RowId {
    RowId(id.as_u128())
}
