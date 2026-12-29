use genius_locus_kit::brain::duty_queue::DutyRetrainOutcome;
use genius_locus_kit::GeniusLocusKitError;

pub(crate) enum RetrainBasisDutyRun {
    Poisoned,
    DutyFailed(GeniusLocusKitError),
    Skipped,
    Ran(DutyRetrainOutcome),
}
