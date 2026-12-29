// fan_out/estate_recall_contribution.rs — EstateRecallContribution, one
// estate's share of a fan-out recall.

use crate::handle::EstateHandle;

/// One estate's contribution to a fan-out recall.
///
/// The contribution carries the recalled drawer ids (`drawer_ids`): the
/// conformance unit is the per-estate id SET (which drawers each overlapping
/// estate recalled), so ids are carried rather than full `Drawer` payloads.
/// The fan-out routes the supplied `RecallFrame` through each overlapping
/// estate's live `locus_kit::Estate.recall` (the same surface a caller reaches
/// through `estate_for`), so the ids are real recalled rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EstateRecallContribution {
    pub handle: EstateHandle,
    pub drawer_ids: Vec<String>,
}
