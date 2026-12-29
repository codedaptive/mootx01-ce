use super::{WingLexiconRan, WingLexiconVerdict};
use crate::brain::duty_queue::DutyKind;
use crate::signal_read::SignalReadError;
use crate::{EstateCoordinator, EstateHandle};

impl EstateCoordinator {
    pub(crate) fn commit_wing_lexicon(&self, handle: &EstateHandle, ran: WingLexiconRan) -> Result<usize, SignalReadError> {
        let kind = DutyKind::WingLexicon;
        if let Some(error) = ran.error {
            return Err(error);
        }
        let mut paid = 0;
        for step in ran.steps {
            self.wing_refusal_held(handle, &step.wing, &step.revision, ran.budget);
            match step.verdict {
                WingLexiconVerdict::Hold => {
                    self.hold_wing_refusal(handle, &step.wing, step.revision, ran.budget);
                    self.duty_scope_refused(handle, kind, &step.wing);
                }
                WingLexiconVerdict::Refused => self.duty_scope_refused(handle, kind, &step.wing),
                WingLexiconVerdict::Paid => {
                    self.duty_scope_paid(handle, kind, &step.wing);
                    paid = 1;
                }
            }
        }
        if ran.gave_way {
            self.duty_batch_ran(handle, kind);
        }
        Ok(paid)
    }
}
