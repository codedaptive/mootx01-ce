use corpus_kit_providers::room_topic_store::RoomTopicBuildReport;

pub(crate) enum RoomTopicsStep {
    Settled(String),
    Built(String, RoomTopicBuildReport),
}
