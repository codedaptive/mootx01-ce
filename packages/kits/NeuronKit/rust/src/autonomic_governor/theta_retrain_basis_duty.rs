use genius_locus_kit::brain::duty_queue::{DutyRetrainOutcome, RetrainBasisReason};

use super::retrain_basis_duty_run::RetrainBasisDutyRun;
use super::run_retrain_basis_duty::run_retrain_basis_duty;
use super::AutonomicGovernor;

impl AutonomicGovernor {
    pub(super) fn theta_retrain_basis_duty(
        &mut self,
        live_vocab: Option<i64>,
        now_millis: i64,
        now_epoch_secs: f64,
    ) {
        match run_retrain_basis_duty(&self.coord, &self.handle, RetrainBasisReason::VocabularyDrift, now_millis, "REM-THETA") {
            RetrainBasisDutyRun::Poisoned => {
                eprintln!(
                    "AutonomicGovernor: REM-THETA basis-retrain skipped (coordinator lock poisoned); baseline not advanced"
                );
                self.dreaming.report_theta_retrain(false, now_epoch_secs);
            }
            RetrainBasisDutyRun::DutyFailed(error) => {
                eprintln!("AutonomicGovernor: REM-THETA basis-retrain failed: {error:?}; baseline not advanced");
                self.dreaming.report_dream_error("theta_retrain", &format!("{error:?}"), now_epoch_secs);
            }
            RetrainBasisDutyRun::Skipped | RetrainBasisDutyRun::Ran(DutyRetrainOutcome::NoRetrainRan) => {
                self.dreaming.report_theta_retrain(false, now_epoch_secs);
            }
            RetrainBasisDutyRun::Ran(DutyRetrainOutcome::Degraded) => {
                eprintln!(
                    "AutonomicGovernor: REM-THETA basis-retrain DEGRADED (backstop reached); baseline not advanced"
                );
                self.dreaming.report_theta_retrain(false, now_epoch_secs);
            }
            RetrainBasisDutyRun::Ran(DutyRetrainOutcome::Completed) => {
                if let Some(live_vocab) = live_vocab {
                    self.dreaming.advance_reindex_vocab(live_vocab);
                }
                self.dreaming.report_theta_retrain(true, now_epoch_secs);
            }
        }
    }
}
