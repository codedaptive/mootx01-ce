use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::brain::signals::{
    ByReferenceValiditySignal, ConsolidationSignal, ContradictionSweepSignal, DecaySweepSignal,
    EndOfDayTournamentSignal, FactExtractionSignal, MaintenanceSignal, TemporalCausalitySignal,
    TrainingSignal,
};
use neuron_kit::autonomic_governor::AutonomicGovernor;

use super::preference_reconciler::PreferenceReconciler;
use super::reconcile_runtime_signal::reconcile_runtime_signal;
use crate::server::redact_estate_secret;
use super::enqueue_signal_duty::enqueue_signal_duty;
use super::{fail_closed_runtime_signals, rebuild_fact_cycle};
use crate::runtime::read_estate_preference;

impl PreferenceReconciler {
    /// Row-debt duties ride QueueKit (`duty_queue`): queue what the estate owes
    /// now (the duty workers pay it off the tick; the span and fact signals
    /// drain their own streams inside their cycles), then reconcile the
    /// signals. A failed reconciliation fails every managed signal closed and
    /// returns the error, which makes the governor skip this tick.
    pub(super) fn before_tick(&mut self, governor: &mut AutonomicGovernor, now: SystemTime) -> Result<(), String> {
        let now_ms = now.duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as i64;
        let secret = self.connection_secret.as_deref();
        match self.coord.lock() {
            Ok(coordinator) => {
                if let Err(e) = coordinator.enqueue_owed_duties(&self.handle, now_ms) {
                    eprintln!("AriaResident duty enqueue failed: {}", redact_estate_secret(&format!("{e:?}"), secret));
                }
            }
            Err(e) => eprintln!(
                "AriaResident duty tick skipped — coordinator lock poisoned: {}",
                redact_estate_secret(&e.to_string(), secret)
            ),
        }
        let reconciliation = self.reconcile(governor, now);
        if reconciliation.is_err() {
            fail_closed_runtime_signals::fail_closed_runtime_signals(governor, &mut self.registered_ids);
        }
        reconciliation
    }

    /// One reconciliation pass over the nine managed signals.
    fn reconcile(&mut self, governor: &mut AutonomicGovernor, now: SystemTime) -> Result<(), String> {
        use genius_locus_kit::EstatePreferenceKey as Key;
        let coord = Arc::clone(&self.coord);
        let handle = self.handle;
        let enabled = |key: Key| {
            read_estate_preference(&coord, &handle, key)
                .map(|v| v != genius_locus_kit::EstatePreferenceValue::Off)
                .ok_or_else(|| format!("preference {} unreadable", key.as_str()))
        };
        let registered = &mut self.registered_ids;

        let fact_cadence_secs = self.fact_cadence_secs;
        let signal_coord = Arc::clone(&coord);
        let slot = &self.fact_cycle_slot;
        let config_dir = self.config_dir.as_deref();
        let secret = self.connection_secret.as_deref();
        self.fact_latch.reconcile(
            governor,
            registered,
            enabled(Key::FactExtraction)?,
            now,
            || {
                rebuild_fact_cycle::rebuild_fact_cycle(&coord, handle, config_dir, slot, secret)?;
                Some(
                    // Enqueue only (§ DUTY_LIFECYCLE): the duty worker pays the
                    // batch off the tick through the cycle in the slot.
                    FactExtractionSignal::spec_with_cadence(
                        fact_cadence_secs,
                        Arc::new(move || enqueue_signal_duty(&signal_coord, &handle, DutyKind::FactExtraction)),
                    ),
                )
            },
        )?;
        let consolidation = self.consolidation_cycle.clone();
        reconcile_runtime_signal(
            governor,
            registered,
            ConsolidationSignal::SIGNAL_NAME,
            enabled(Key::Consolidation)?,
            now,
            || consolidation.map(|cycle| ConsolidationSignal::spec(Arc::new(move || cycle()))),
        )?;
        let contradiction = self.contradiction_sweep_cycle.clone();
        reconcile_runtime_signal(
            governor,
            registered,
            ContradictionSweepSignal::SIGNAL_NAME,
            enabled(Key::ContradictionSweep)?,
            now,
            || contradiction.map(|cycle| ContradictionSweepSignal::spec(Arc::new(move || cycle()))),
        )?;
        let maintenance = enabled(Key::Maintenance)?;
        let cycle = Arc::clone(&self.maintenance_cycle);
        reconcile_runtime_signal(governor, registered, MaintenanceSignal::SIGNAL_NAME, maintenance, now, || {
            Some(MaintenanceSignal::spec(Arc::new(move || cycle())))
        })?;
        let cycle = Arc::clone(&self.decay_cycle);
        reconcile_runtime_signal(governor, registered, DecaySweepSignal::SIGNAL_NAME, maintenance, now, || {
            Some(DecaySweepSignal::spec(Arc::new(move || cycle())))
        })?;
        let cycle = Arc::clone(&self.by_reference_cycle);
        reconcile_runtime_signal(
            governor,
            registered,
            ByReferenceValiditySignal::SIGNAL_NAME,
            maintenance,
            now,
            || Some(ByReferenceValiditySignal::spec(Arc::new(move || cycle()))),
        )?;
        let adaptive = enabled(Key::AdaptiveRecall)?;
        let cycle = Arc::clone(&self.fold_cycle);
        reconcile_runtime_signal(governor, registered, TemporalCausalitySignal::SIGNAL_NAME, adaptive, now, || {
            Some(TemporalCausalitySignal::spec(Arc::new(move || cycle())))
        })?;
        let cycle = Arc::clone(&self.training_cycle);
        reconcile_runtime_signal(governor, registered, TrainingSignal::SIGNAL_NAME, adaptive, now, || {
            Some(TrainingSignal::spec(Arc::new(move || cycle())))
        })?;
        let cycle = Arc::clone(&self.tournament_cycle);
        reconcile_runtime_signal(
            governor,
            registered,
            EndOfDayTournamentSignal::SIGNAL_NAME,
            adaptive,
            now,
            || Some(EndOfDayTournamentSignal::spec(Arc::new(move || cycle()))),
        )?;
        Ok(())
    }
}
