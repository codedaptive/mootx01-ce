// centroid_arctic/lane_member_row.rs — one member source of one lane.

use serde::{Deserialize, Serialize};
/// One member source of one lane, in the `p05-container-members` stream under
/// `"<source_id>|<lane key>"`. Source ids come first so every lane a source sits in is one prefix
/// read (`"<source_id>|"`), which is how a moved or removed drawer finds the containers its
/// current ancestry no longer names.
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct LaneMemberRow {
    pub(super) incarnation: i64,
    pub(super) contribution: corpus_kit::CentroidContribution,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub(super) arctic_token: Option<String>,
}
