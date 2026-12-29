use super::run_room_topics;
use crate::signal_read::SignalReadError;
use crate::{EstateCoordinator, EstateHandle};
use corpus_kit_providers::room_topic_store::{RoomTopicBuildReport, RoomTopicStore};
use std::collections::BTreeMap;

impl EstateCoordinator {
    pub(crate) fn room_topics_owed_rooms(&self, handle: &EstateHandle)
        -> Result<Option<Vec<String>>, SignalReadError> {
        let corpus = self.corpus_for(handle).ok_or_else(|| SignalReadError::Underlying("no corpus".into()))?;
        let (storage, vectors, _) = corpus.scoped_lsa_resources();
        let store = RoomTopicStore::new(storage, vectors);
        let mut owed = Vec::new();
        for (room, _) in self.room_topic_rooms(handle)? {
            if self.duty_count_gives_way() { return Ok(None); }
            let cohort = self.room_topic_cohort(handle, &room, 10_000_000)?;
            if cohort.len() < 3 { continue; }
            if store.needs_rebuild(&room, &cohort).map_err(SignalReadError::Underlying)? { owed.push(room); }
        }
        Ok(Some(owed))
    }
    pub fn run_room_topics_batch(&self, handle: &EstateHandle, limit: usize, now_millis: i64)
        -> Result<BTreeMap<String, RoomTopicBuildReport>, SignalReadError> {
        let work = self.prepare_room_topics_work(handle, limit, now_millis)?;
        self.commit_room_topics(handle, run_room_topics(&work, &self.foreground_gate.clone()))
    }
}
