use super::{room_topic_documents_in, room_topic_eligible_in, RoomTopicCandidate};
use crate::signal_read::{signal_underlying, SignalReadError};
use crate::{EstateCoordinator, EstateHandle};
use corpus_kit_providers::room_topic_store::RoomTopicDocument;

impl EstateCoordinator {
    pub(crate) fn room_topic_cohort(&self, handle: &EstateHandle, room_id: &str, max_documents: usize)
        -> Result<Vec<RoomTopicDocument>, SignalReadError> {
        let eligible = self.room_topic_eligible(handle, room_id, max_documents)?;
        self.room_topic_documents(handle, eligible)
    }
    pub(crate) fn room_topic_eligible(&self, handle: &EstateHandle, room_id: &str, max_documents: usize)
        -> Result<Vec<RoomTopicCandidate>, SignalReadError> {
        let estate = self.estate_for(handle).map_err(signal_underlying)?;
        room_topic_eligible_in(estate, room_id, max_documents)
    }
    pub(crate) fn room_topic_documents(&self, handle: &EstateHandle, eligible: Vec<RoomTopicCandidate>)
        -> Result<Vec<RoomTopicDocument>, SignalReadError> {
        let corpus = self.corpus_for(handle).ok_or_else(|| SignalReadError::Underlying("no corpus".into()))?;
        room_topic_documents_in(&corpus, eligible)
    }
}
