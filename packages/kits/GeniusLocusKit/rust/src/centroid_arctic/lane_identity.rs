// centroid_arctic/lane_identity.rs — the key fields of a lane checkpoint row in any format this kit has
// written.

use serde::Deserialize;
/// The identity of a lane checkpoint row in any format this kit has written: enough to key it.
/// A row this build cannot decode as a `LaneCentroidCheckpoint` (an older format) is still found,
/// overwritten, and the estate owed a rebuild.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct LaneIdentity { pub(super) node_id: String, pub(super) accumulator: LaneIdentitySpace }
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct LaneIdentitySpace { pub(super) space_id: String }
