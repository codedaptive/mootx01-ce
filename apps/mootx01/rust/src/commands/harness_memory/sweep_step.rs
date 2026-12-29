use crate::core::prompt_answer::PromptAnswer;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SweepStep {
    Ingest,
    Skip,
}

impl SweepStep {
    pub(super) fn decide(carried_all: bool, answer: impl FnOnce() -> PromptAnswer) -> (Self, bool) {
        if carried_all {
            return (Self::Ingest, true);
        }
        match answer() {
            PromptAnswer::All => (Self::Ingest, true),
            PromptAnswer::Yes => (Self::Ingest, false),
            PromptAnswer::No => (Self::Skip, false),
        }
    }
}
