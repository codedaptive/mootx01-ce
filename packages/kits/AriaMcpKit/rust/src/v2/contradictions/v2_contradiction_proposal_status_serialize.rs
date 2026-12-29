use serde::{ser::SerializeMap, Serialize};

use super::v2_contradiction_proposal_status::V2ContradictionProposalStatus;

impl Serialize for V2ContradictionProposalStatus {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut map = serializer.serialize_map(Some(match self {
            Self::Settled => 1,
            Self::Created { .. } | Self::Existing { .. } => 3,
        }))?;
        match self {
            Self::Created { tunnel_id, lifecycle } => {
                map.serialize_entry("status", "created")?;
                map.serialize_entry("tunnel_id", tunnel_id)?;
                map.serialize_entry("lifecycle", lifecycle)?;
            }
            Self::Existing { tunnel_id, lifecycle } => {
                map.serialize_entry("status", "existing")?;
                map.serialize_entry("tunnel_id", tunnel_id)?;
                map.serialize_entry("lifecycle", lifecycle)?;
            }
            Self::Settled => {
                map.serialize_entry("status", "settled")?;
            }
        }
        map.end()
    }
}
