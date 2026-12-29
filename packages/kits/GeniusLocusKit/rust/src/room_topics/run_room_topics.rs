use super::{build_room_topics_in, room_topic_documents_in, room_topic_eligible_in, RoomTopicsRan, RoomTopicsStep,
    RoomTopicsWork};
use crate::brain::duty_queue::duty_step_may_continue;
use crate::brain::foreground_gate::ForegroundGate;
use crate::signal_read::SignalReadError;
use crate::EstateCoordinator;
use corpus_kit_providers::room_topic_store::RoomTopicStore;
use std::sync::atomic::AtomicBool;

pub(crate) fn run_room_topics(work: &RoomTopicsWork, gate: &ForegroundGate) -> RoomTopicsRan {
    let (storage, vectors, _) = work.corpus.scoped_lsa_resources();
    let store = RoomTopicStore::new(storage, vectors);
    let cancel = AtomicBool::new(false);
    let mut ran = RoomTopicsRan { steps: Vec::new(), gave_way: false, error: None };
    let mut built = 0usize;
    for room in &work.owed {
        if built >= work.limit { break; }
        if !duty_step_may_continue(gate) {
            ran.gave_way = true;
            break;
        }
        match room_step(work, &store, room, &cancel) {
            Ok(step) => {
                if matches!(&step, RoomTopicsStep::Built(_, report) if report.completed) { built += 1; }
                ran.steps.push(step);
            }
            Err(error) => {
                ran.error = Some(error);
                break;
            }
        }
    }
    ran
}

fn room_step(work: &RoomTopicsWork, store: &RoomTopicStore, room: &str, cancel: &AtomicBool)
    -> Result<RoomTopicsStep, SignalReadError> {
    let eligible = room_topic_eligible_in(&work.estate, room, work.options.max_documents)?;
    let membership = EstateCoordinator::room_topic_membership(&eligible);
    let cohort = room_topic_documents_in(&work.corpus, eligible)?;
    if cohort.len() < 3 || !store.needs_rebuild(room, &cohort).map_err(SignalReadError::Underlying)? {
        return Ok(RoomTopicsStep::Settled(room.to_string()));
    }
    build_room_topics_in(&work.estate, &work.corpus, room, &cohort, &membership, work.now_millis, &work.options, cancel)
        .map(|report| RoomTopicsStep::Built(room.to_string(), report))
}
