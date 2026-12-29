use corpus_kit::CorpusContentEngine;
use corpus_kit_providers::room_topic_store::RoomTopicBuildOptions;
use locus_kit::estate::Estate;
use std::sync::Arc;

pub(crate) struct RoomTopicsWork {
    pub(crate) owed: Vec<String>,
    pub(crate) estate: Estate,
    pub(crate) corpus: Arc<CorpusContentEngine>,
    pub(crate) limit: usize,
    pub(crate) options: RoomTopicBuildOptions,
    pub(crate) now_millis: i64,
}
