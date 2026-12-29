use super::{subject_cut_to_contract, GeniusLocusKitError, SubjectBackfillReport, SubjectBackfillStop, SubjectBackfillWork,
    SubjectProducerError};
use crate::brain::foreground_gate::ForegroundGate;

fn failed(e: locus_kit::error::LocusKitError) -> SubjectBackfillStop {
    SubjectBackfillStop::Failed(GeniusLocusKitError::UnderlyingEstateFailure { reason: e.to_string() })
}

pub(crate) fn run_subject_backfill_model(work: &SubjectBackfillWork, gate: Option<&ForegroundGate>)
    -> Result<SubjectBackfillReport, SubjectBackfillStop> {
    let SubjectBackfillWork { estate, producer, batch_limit, waiting, now } = work;
    let pipeline = producer.pipeline_version();
    let regenerates = producer.regenerates_pipelines();
    let report = |written, refused| -> Result<SubjectBackfillReport, SubjectBackfillStop> {
        let remaining_debt = estate.count_subject_debt_for_producer(&regenerates, Some(pipeline))
            .map_err(failed)?;
        Ok(SubjectBackfillReport { written, refused, skipped_inadmissible: 0, remaining_debt })
    };
    if *waiting {
        return report(0, 0);
    }
    let batch = estate.subject_debt_batch_for_producer(*batch_limit, &regenerates, Some(pipeline))
        .map_err(failed)?;
    let (mut written, mut refused) = (0usize, 0usize);
    for drawer in &batch {
        if gate.is_some_and(ForegroundGate::is_busy) {
            break;
        }
        let refusal = match producer.subject_for_content(&drawer.content) {
            Err(SubjectProducerError::Unavailable(reason)) => return Err(SubjectBackfillStop::Unavailable(reason)),
            Err(SubjectProducerError::Refused(reason)) => reason,
            Ok(answer) => {
                let candidate = subject_cut_to_contract(&answer);
                let violations = locus_kit::subject_register::violations(&candidate);
                if violations.is_empty() {
                    estate.set_subject_representation(&drawer.id, &candidate, pipeline, *now)
                        .map_err(failed)?;
                    written += 1;
                    continue;
                }
                crate::brain::subject_inadmissible_reason::subject_inadmissible_reason(&violations)
            }
        };
        estate.mark_subject_refused(&drawer.id, pipeline, &refusal, *now).map_err(failed)?;
        refused += 1;
    }
    report(written, refused)
}
