use std::cell::Cell;
use crate::process_policy::EngineRefusalRule;
use super::{ModelComputeUnit, RungFailure, WalkRule};

thread_local! {
    pub(super) static REFUSED: Cell<bool> = const { Cell::new(false) };
    pub(super) static NOTES: Cell<usize> = const { Cell::new(0) };
}

pub(super) fn refused_in_process() -> bool {
    REFUSED.with(Cell::get)
}

pub(super) fn note_refusal() {
    NOTES.with(|notes| notes.set(notes.get() + 1));
}

pub(super) fn walk_rule(waits: bool, start: ModelComputeUnit) -> WalkRule {
    let refusal = if waits { EngineRefusalRule::Wait } else { EngineRefusalRule::FallBack };
    WalkRule { refusal, start, refused_in_process, note_refusal }
}

pub(super) fn absent(text: &str) -> Option<RungFailure<String>> { Some(RungFailure::Absent(text.into())) }
pub(super) fn refused(text: &str) -> Option<RungFailure<String>> { Some(RungFailure::Refused(text.into())) }
pub(super) fn failed(text: &str) -> Option<RungFailure<String>> { Some(RungFailure::Failed(text.into())) }
pub(super) fn asset(text: &str) -> Option<RungFailure<String>> { Some(RungFailure::Asset(text.into())) }
