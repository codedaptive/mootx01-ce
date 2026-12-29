//! `RoomTopicRead`.

use super::{RoomTopicChest, RoomTopicLabel};

#[derive(Clone, Debug)]
pub struct RoomTopicRead {
    pub generation: String, pub model_id: String, pub rank: usize,
    pub topics: Vec<RoomTopicLabel>, pub chests: Vec<RoomTopicChest>,
}
