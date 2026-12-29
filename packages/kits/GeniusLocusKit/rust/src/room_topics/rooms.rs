// room_topics/rooms.rs — the EstateCoordinator reads that list an estate's live
// rooms, estate-wide or within named wings.

use crate::signal_read::{signal_underlying, SignalReadError};
use crate::{EstateCoordinator, EstateHandle};
use uuid::Uuid;

impl EstateCoordinator {
    pub(crate) fn room_topic_rooms(&self, handle: &EstateHandle)
        -> Result<Vec<(String, String)>, SignalReadError> {
        let estate = self.estate_for(handle).map_err(signal_underlying)?;
        let Some(nodes) = estate.node_store() else { return Ok(Vec::new()); };
        let Some(root) = nodes.root_node().map_err(signal_underlying)?
            else { return Ok(Vec::new()); };
        let wings: Vec<_> = nodes.child_nodes(root.id).map_err(signal_underlying)?
            .into_iter().filter(|wing| wing.tombstoned_hlc.is_none()).map(|wing| wing.id).collect();
        Self::live_rooms_of(nodes.as_ref(), &wings)
    }
    /// The live rooms of the named wings only, sorted by id: one child read
    /// per wing, so the import tail's topic pass scales with the wings the
    /// import touched, not with the estate.
    pub(crate) fn room_topic_rooms_in(&self, handle: &EstateHandle, wing_ids: &[String])
        -> Result<Vec<(String, String)>, SignalReadError> {
        let estate = self.estate_for(handle).map_err(signal_underlying)?;
        let Some(nodes) = estate.node_store() else { return Ok(Vec::new()); };
        let wings = wing_ids.iter().map(|id| Uuid::parse_str(id)
            .map_err(|_| SignalReadError::Underlying("invalid wing ID".into()))).collect::<Result<Vec<_>, _>>()?;
        Self::live_rooms_of(nodes.as_ref(), &wings)
    }
    fn live_rooms_of(nodes: &locus_kit::node_store::NodeStore, wings: &[Uuid])
        -> Result<Vec<(String, String)>, SignalReadError> {
        let mut rooms = Vec::new();
        for wing in wings {
            for room in nodes.child_nodes(*wing).map_err(signal_underlying)? {
                if room.tombstoned_hlc.is_none() { rooms.push((room.id.to_string(), room.display_name)); }
            }
        }
        rooms.sort_by(|a,b| a.0.cmp(&b.0));
        Ok(rooms)
    }
}
