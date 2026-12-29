//! `RoomTopicChest`.

#[derive(Clone, Debug)]
pub struct RoomTopicChest { pub chest_id: String, pub score: f64, pub source_ids: Vec<String>,
    pub strongest_topic: usize }
