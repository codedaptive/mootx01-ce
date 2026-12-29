use super::{V2DreamCycleReceipt, V2DreamSourceOutcome, V2DreamStatus};

impl V2DreamSourceOutcome {
    pub fn status(&self) -> V2DreamStatus {
        match self {
            Self::Completed(_) => V2DreamStatus::Completed,
            Self::Active => V2DreamStatus::Active,
            Self::AlreadyRunning => V2DreamStatus::AlreadyRunning,
            Self::Queued => V2DreamStatus::Queued,
        }
    }

    pub fn receipt(&self) -> Option<&V2DreamCycleReceipt> {
        match self { Self::Completed(value) => Some(value), _ => None }
    }
}
