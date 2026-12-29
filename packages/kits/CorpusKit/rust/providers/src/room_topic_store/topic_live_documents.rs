use super::topic_live_member::TopicLiveMember;
use super::RoomTopicDocument;

pub(super) fn topic_live_documents(documents: &[RoomTopicDocument]) -> Vec<TopicLiveMember<'_>> {
    documents.iter().map(|r| TopicLiveMember { id: &r.id, chest_id: &r.chest_id, revision: Some(r.revision),
        digest: Some(&r.digest), state: r.raw_state, tier: r.raw_sensitivity }).collect()
}
