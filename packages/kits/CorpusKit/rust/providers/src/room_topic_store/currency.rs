//! Whether a room's topics are current: `RoomTopicStore::is_current`,
//! `RoomTopicStore::needs_rebuild` and `RoomTopicStore::owed_rooms`.

use std::collections::BTreeMap;

use super::topic_basis_needs_rebuild::topic_basis_needs_rebuild;
use super::topic_live_documents::topic_live_documents;
use super::{RoomTopicDocument, RoomTopicStore};

impl RoomTopicStore {
    pub fn is_current(&self, room_id: &str, membership_revision: &str) -> Result<bool, String> {
        let model = Self::model_id(room_id)?;
        Ok(self.load(&model, self.serving(&model)?)?.is_some_and(|(basis, _)| basis.membership_revision == membership_revision))
    }
    pub fn needs_rebuild(&self, room_id: &str, current_documents: &[RoomTopicDocument]) -> Result<bool, String> {
        let model = Self::model_id(room_id)?;
        let Some((old, _)) = self.load(&model, self.serving(&model)?)? else { return Ok(current_documents.len() >= 3); };
        Ok(topic_basis_needs_rebuild(&old.members, &topic_live_documents(current_documents)))
    }

    pub fn owed_rooms(&self, rooms: &BTreeMap<String, String>) -> Result<Vec<String>, String> {
        rooms.iter().filter_map(|(room, revision)| match self.is_current(room, revision) {
            Ok(true) => None, Ok(false) => Some(Ok(room.clone())), Err(error) => Some(Err(error)),
        }).collect()
    }
}
