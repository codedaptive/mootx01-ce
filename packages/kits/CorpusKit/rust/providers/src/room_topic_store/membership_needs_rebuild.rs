use super::topic_basis_needs_rebuild::topic_basis_needs_rebuild;
use super::topic_live_member::TopicLiveMember;
use super::{RoomTopicMembershipRow, RoomTopicStore};

impl RoomTopicStore {
    pub fn membership_needs_rebuild(&self, room_id: &str, membership: &[RoomTopicMembershipRow]) -> Result<bool, String> {
        let model = Self::model_id(room_id)?;
        let Some((old, _)) = self.load(&model, self.serving(&model)?)? else { return Ok(membership.len() >= 3); };
        let live: Vec<TopicLiveMember<'_>> = membership.iter().map(|r| TopicLiveMember { id: &r.id, chest_id: &r.chest_id,
            revision: None, digest: None, state: r.raw_state, tier: r.raw_sensitivity }).collect();
        Ok(topic_basis_needs_rebuild(&old.members, &live))
    }
}
