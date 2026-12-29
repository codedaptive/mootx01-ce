// room_topics/room_topic_candidate.rs — RoomTopicCandidate, one admitted room
// drawer before its text is read.

/// A room drawer admitted to the topic cohort, before its text is read.
pub(crate) struct RoomTopicCandidate { pub id: String, pub chest_id: String, pub state: i64, pub tier: i64 }
