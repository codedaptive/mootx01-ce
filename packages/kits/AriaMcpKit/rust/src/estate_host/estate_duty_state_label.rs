use super::EstateDutyState;

impl EstateDutyState {
    /// The fixture word for this state.
    pub fn label(self) -> &'static str {
        match self {
            EstateDutyState::NotStarted => "notStarted",
            EstateDutyState::Starting => "starting",
            EstateDutyState::Running => "running",
            EstateDutyState::Stopped => "stopped",
            EstateDutyState::Unhosted => "unhosted",
        }
    }
}
