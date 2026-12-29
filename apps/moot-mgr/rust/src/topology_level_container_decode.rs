// topology_level_container_decode.rs — TopologyLevelContainerDecode: one stored snapshot wing,
// room or chest group. Twin of Swift TopologyLevelContainerDecode.
//
// GLK writes `hidden` when no live drawer under the container is bulk-exportable, and then no
// `name`. A null reads as an absent key. A container whose `hidden` is missing or null reads
// as hidden, so a name never leaks by omission.

use serde::{Deserialize, Deserializer};

use crate::topology_null_as_default::topology_null_as_default;

/// A wing (`wingId` and `roomId` absent), a room (`wingId`) or a chest group (`roomId`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopologyLevelContainerDecode {
    pub id: String,
    #[serde(default)]
    pub wing_id: Option<String>,
    #[serde(default)]
    pub room_id: Option<String>,
    #[serde(default, deserialize_with = "topology_null_as_default")]
    pub live_drawer_count: i64,
    #[serde(default = "hidden_when_absent", deserialize_with = "hidden_when_null")]
    pub hidden: bool,
    #[serde(default)]
    pub name: Option<String>,
}

fn hidden_when_absent() -> bool {
    true
}

fn hidden_when_null<'de, D: Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
    Ok(Option::<bool>::deserialize(deserializer)?.unwrap_or(true))
}

impl TopologyLevelContainerDecode {
    /// The container's label: its `name`, and none when it is hidden even if the snapshot
    /// carries a name (R-354).
    pub fn label(&self) -> Option<String> {
        self.name.clone().filter(|_| !self.hidden)
    }
}
