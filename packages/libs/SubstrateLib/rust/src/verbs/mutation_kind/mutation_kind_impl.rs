use super::MutationKind;

impl MutationKind {
    pub fn token(&self) -> &'static str {
        match self {
            Self::Confirm => "confirm",
            Self::Reject => "reject",
            Self::Contest => "contest",
            Self::Supersede => "supersede",
            Self::AutomatedConfirm => "automated_confirm",
            Self::Decay => "decay",
            Self::Expire => "expire",
            Self::LineageAdvance => "lineage_advance",
            Self::ActuatorConfirm => "actuator_confirm",
        }
    }
}
