use super::{build_wing_lexicon_in, wing_lexicon_documents_in, wing_lexicon_eligible_in, WingLexiconRan, WingLexiconStep,
    WingLexiconVerdict, WingLexiconWork};
use crate::brain::duty_queue::duty_step_may_continue;
use crate::brain::foreground_gate::ForegroundGate;
use crate::signal_read::SignalReadError;
use crate::EstateCoordinator;
use corpus_kit_providers::wing_lexicon_store::WingLexiconError;

pub(crate) fn run_wing_lexicon(work: &WingLexiconWork, gate: &ForegroundGate) -> WingLexiconRan {
    let mut ran = WingLexiconRan { steps: Vec::new(), gave_way: false, error: None, budget: work.budget };
    for wing in &work.owed {
        if !duty_step_may_continue(gate) {
            ran.gave_way = true;
            break;
        }
        match wing_step(work, wing) {
            Ok(step) => {
                let goes_on = matches!(step.verdict, WingLexiconVerdict::Hold | WingLexiconVerdict::Refused);
                ran.steps.push(step);
                if !goes_on { break; }
            }
            Err(error) => {
                ran.error = Some(error);
                break;
            }
        }
    }
    ran
}

fn wing_step(work: &WingLexiconWork, wing: &str) -> Result<WingLexiconStep, SignalReadError> {
    let eligible = wing_lexicon_eligible_in(&work.estate, wing, work.budget)?;
    let corpus = work.corpus.as_deref().ok_or_else(|| SignalReadError::Underlying("no corpus".into()))?;
    let cohort = wing_lexicon_documents_in(corpus, &eligible)?;
    let revision = EstateCoordinator::wing_lexicon_revision(&cohort, wing);
    let held = work.held.get(wing).is_some_and(|(at, budget)| *at == revision && *budget == work.budget);
    let verdict = if held || !(3..=work.budget).contains(&cohort.len()) {
        WingLexiconVerdict::Hold
    } else {
        match build_wing_lexicon_in(&work.estate, corpus, wing, &cohort, &EstateCoordinator::wing_lexicon_membership(&eligible),
            work.now_millis / 1000, work.budget) {
            Ok(report) if report.completed => WingLexiconVerdict::Paid,
            Ok(_) => WingLexiconVerdict::Refused,
            Err(WingLexiconError::WorkLimit) => WingLexiconVerdict::Hold,
            Err(error) => return Err(SignalReadError::Underlying(error.to_string())),
        }
    };
    Ok(WingLexiconStep { wing: wing.to_string(), revision, verdict })
}
