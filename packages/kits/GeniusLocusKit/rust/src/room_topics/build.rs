use super::{build_room_topics_in, room_topic_documents_in, room_topic_eligible_in, RoomTopicCandidate};
use crate::signal_read::{signal_underlying, SignalReadError};
use crate::{EstateCoordinator, EstateHandle};
use corpus_kit_providers::room_topic_store::{RoomTopicBuildOptions, RoomTopicBuildReport};
use std::sync::atomic::AtomicBool;

impl EstateCoordinator {
    pub(super) fn room_topic_membership(eligible: &[RoomTopicCandidate]) -> Vec<(String, String, i64, i64)> {
        eligible.iter().map(|c| (c.id.clone(), c.chest_id.clone(), c.state, c.tier)).collect()
    }
    pub fn rebuild_room_topics(&self, handle: &EstateHandle, room_id: &str,
        now_millis: i64, options: &RoomTopicBuildOptions, should_cancel: &AtomicBool)
        -> Result<RoomTopicBuildReport, SignalReadError> {
        let estate = self.estate_for(handle).map_err(signal_underlying)?;
        let eligible = room_topic_eligible_in(estate, room_id, options.max_documents)?;
        let membership = Self::room_topic_membership(&eligible);
        let corpus = self.corpus_for(handle).ok_or_else(|| SignalReadError::Underlying("no corpus".into()))?;
        let cohort = room_topic_documents_in(&corpus, eligible)?;
        build_room_topics_in(estate, &corpus, room_id, &cohort, &membership, now_millis, options, should_cancel)
    }
}
