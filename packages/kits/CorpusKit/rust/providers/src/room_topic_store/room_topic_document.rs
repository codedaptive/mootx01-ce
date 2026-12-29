//! `RoomTopicDocument`.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoomTopicDocument {
    pub id: String, pub chest_id: String, pub revision: i64, pub digest: String,
    pub text: String, pub raw_state: i64, pub raw_sensitivity: i64,
}
