use super::{RoomTopicsRan, RoomTopicsStep};
use crate::brain::duty_queue::DutyKind;
use crate::signal_read::SignalReadError;
use crate::{EstateCoordinator, EstateHandle};
use corpus_kit_providers::room_topic_store::RoomTopicBuildReport;
use std::collections::BTreeMap;

impl EstateCoordinator {
    pub(crate) fn commit_room_topics(&self, handle: &EstateHandle, ran: RoomTopicsRan)
        -> Result<BTreeMap<String, RoomTopicBuildReport>, SignalReadError> {
        if let Some(error) = ran.error {
            return Err(error);
        }
        let mut reports = BTreeMap::new();
        for step in ran.steps {
            match step {
                RoomTopicsStep::Settled(room) => self.duty_scope_paid(handle, DutyKind::RoomTopics, &room),
                RoomTopicsStep::Built(room, report) => {
                    if report.completed {
                        self.duty_scope_paid(handle, DutyKind::RoomTopics, &room);
                    } else {
                        self.duty_scope_refused(handle, DutyKind::RoomTopics, &room);
                    }
                    reports.insert(room, report);
                }
            }
        }
        if ran.gave_way {
            self.duty_batch_ran(handle, DutyKind::RoomTopics);
        }
        Ok(reports)
    }
}
