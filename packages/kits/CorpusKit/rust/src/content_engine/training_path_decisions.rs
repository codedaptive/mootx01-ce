// training_path_decisions.rs: `CorpusContentEngine` provider training admission (`provider_training_parallelism*`), the training-path decision records and `check_retraining_budget`.

use super::*;

impl CorpusContentEngine {
    /// Conservative provider-level training admission. The per-worker memory
    /// envelope mirrors the migration capacity gate (2 GiB fixed + 320 KiB per
    /// active content row). At least one worker is always retained, so a
    /// constrained host still makes progress.
    pub(super) fn provider_training_parallelism(content_count: usize, provider_count: usize) -> usize {
        if provider_count == 0 {
            return 1;
        }
        let explicit = std::env::var("MOOT_PROVIDER_TRAINING_MEMORY_BUDGET_BYTES")
            .ok()
            .and_then(|raw| raw.parse::<u64>().ok())
            .filter(|value| *value > 0)
            .or_else(|| {
                std::env::var("MOOT_MIGRATION_MEMORY_BUDGET_BYTES")
                    .ok()
                    .and_then(|raw| raw.parse::<u64>().ok())
                    .filter(|value| *value > 0)
            });
        let budget = explicit
            .or_else(physical_memory_bytes)
            .unwrap_or(0)
            .saturating_mul(if explicit.is_some() { 1 } else { 4 })
            / if explicit.is_some() { 1 } else { 5 };
        let cpu_workers = std::thread::available_parallelism()
            .map(|count| count.get())
            .unwrap_or(1);
        Self::provider_training_parallelism_with_budget(
            content_count,
            provider_count,
            budget,
            cpu_workers,
        )
    }

    pub(super) fn provider_training_parallelism_with_budget(
        content_count: usize,
        provider_count: usize,
        budget: u64,
        cpu_workers: usize,
    ) -> usize {
        if provider_count == 0 {
            return 1;
        }
        let per_worker = 2u64
            .saturating_mul(1_024 * 1_024 * 1_024)
            .saturating_add((content_count as u64).saturating_mul(320 * 1_024));
        let memory_workers = ((budget / per_worker.max(1)) as usize).max(1);
        provider_count.min(cpu_workers).min(memory_workers).max(1)
    }

    /// Record a training-path decision for the given model_id, overwriting any
    /// prior entry for this model within this train call.
    pub(super) fn record_path_decision(
        &self,
        model_id: &str,
        decision: TrainingPathDecision,
    ) -> CorpusKitResult<()> {
        let mut guard = self.training_path_decisions.lock().map_err(|_| {
            CorpusKitError::StoreUnavailable("training_path_decisions mutex poisoned".into())
        })?;
        guard.insert(model_id.to_string(), decision);
        Ok(())
    }

    /// Record a training-path decision ONLY if no decision is already recorded
    /// for the given model_id within this train call. Used by the corpus-path
    /// publication loop to avoid overwriting a decision already set by the
    /// retain-loop guard path.
    pub(super) fn record_path_decision_if_absent(
        &self,
        model_id: &str,
        decision: TrainingPathDecision,
    ) -> CorpusKitResult<()> {
        let mut guard = self.training_path_decisions.lock().map_err(|_| {
            CorpusKitError::StoreUnavailable("training_path_decisions mutex poisoned".into())
        })?;
        guard.entry(model_id.to_string()).or_insert(decision);
        Ok(())
    }

    pub(super) fn check_retraining_budget(budget: Option<&RetrainingBudget>) -> CorpusKitResult<()> {
        if let Some(reason) = budget.and_then(RetrainingBudget::cancellation_reason) {
            return Err(CorpusKitError::RetrainingSkipped(reason));
        }
        Ok(())
    }
}
