// impl ObservationStatus: wire text and terminal check.

use super::ObservationStatus;

impl ObservationStatus {
    pub fn raw(&self) -> &'static str {
        match self {
            ObservationStatus::Running => "running",
            ObservationStatus::Done => "done",
            ObservationStatus::DoneWithConcerns => "done_with_concerns",
            ObservationStatus::NeedsContext => "needs_context",
            ObservationStatus::Blocked => "blocked",
        }
    }

    pub fn from_raw(s: &str) -> Option<Self> {
        Some(match s {
            "running" => ObservationStatus::Running,
            "done" => ObservationStatus::Done,
            "done_with_concerns" => ObservationStatus::DoneWithConcerns,
            "needs_context" => ObservationStatus::NeedsContext,
            "blocked" => ObservationStatus::Blocked,
            _ => return None,
        })
    }

    pub fn is_terminal(&self) -> bool {
        !matches!(self, ObservationStatus::Running)
    }
}
