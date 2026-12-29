use super::RoomTopicsWork;
use crate::brain::duty_queue::DutyKind;
use crate::signal_read::{signal_underlying, SignalReadError};
use crate::{EstateCoordinator, EstateHandle};
use corpus_kit_providers::room_topic_store::RoomTopicBuildOptions;

impl EstateCoordinator {
    pub(crate) fn prepare_room_topics_work(&self, handle: &EstateHandle, limit: usize, now_millis: i64)
        -> Result<RoomTopicsWork, SignalReadError> {
        let corpus = self.corpus_for(handle).ok_or_else(|| SignalReadError::Underlying("no corpus".into()))?;
        let owed = self.duty_owed_scopes(handle, DutyKind::RoomTopics, now_millis)
            .map_err(signal_underlying)?;
        let estate = self.estate_for(handle).map_err(signal_underlying)?.clone();
        Ok(RoomTopicsWork { owed, estate, corpus, limit, options: RoomTopicBuildOptions::default(), now_millis })
    }
}
