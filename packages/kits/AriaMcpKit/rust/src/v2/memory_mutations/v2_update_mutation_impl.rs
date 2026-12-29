//! An update mutation's lower verb kind and its wire name.

use locus_kit::frames::MutationKind;

use super::V2UpdateMutation;

impl V2UpdateMutation {
    pub(super) fn lower(&self) -> MutationKind {
        match self {
            Self::Confirm => MutationKind::Confirm,
            Self::Reject => MutationKind::Reject,
            Self::Contest => MutationKind::Contest,
            Self::Resolve => MutationKind::Resolve,
            Self::Supersede => MutationKind::Supersede,
            Self::Revive => MutationKind::Revive,
            Self::Accept => MutationKind::Accept,
            Self::SetSubject(subject) => MutationKind::SetSubject(subject.clone()),
            Self::CorrectSensitivity(value) => MutationKind::CorrectSensitivity(*value),
            Self::CorrectExportability(value) => MutationKind::CorrectExportability(*value),
        }
    }

    /// Returns the wire-format mutation name matching the string that
    /// decode_update_mutation accepts; the update's lower outcome carries it.
    pub fn wire_name(&self) -> &'static str {
        match self {
            Self::Confirm => "confirm",
            Self::Reject => "reject",
            Self::Contest => "contest",
            Self::Resolve => "resolve",
            Self::Supersede => "supersede",
            Self::Revive => "revive",
            Self::Accept => "accept",
            Self::SetSubject(_) => "set_subject",
            Self::CorrectSensitivity(_) => "correct_sensitivity",
            Self::CorrectExportability(_) => "correct_exportability",
        }
    }
}
