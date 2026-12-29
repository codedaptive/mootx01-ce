// brain/duty_queue/duty_limits.rs — duty batch limits, their defaults and
// their settings form.

/// Duty batch limits, the fact source lease, and the consolidation render bound
/// (GENIUSLOCUSKIT_SPEC § DUTY_LIFECYCLE). The host supplies them from the
/// settings module through `configure_duty_limits`; absent, the defaults apply.
/// The span-encode batch is not here: it is an estate manifest value
/// (`provisioned_encoder_batch`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DutyLimits {
    /// Sources per fact-extraction batch.
    pub fact_extraction_batch: usize,
    /// Rows per subject-backfill sweep.
    pub subject_backfill_batch: usize,
    /// Per-source in-flight fence while a model call runs, in seconds. It
    /// must exceed the extractor's request timeout.
    pub fact_source_lease_seconds: u64,
    /// Containers scored per anomaly-sweep batch (ADR-026: a chest is at
    /// most 500 drawers; a first scoring is at most 250 000 pairs, every
    /// later write is linear).
    pub anomaly_sweep_chests: usize,
    /// Rooms re-binned per chest-rebin batch (a re-bin is one sort and one
    /// transaction).
    pub chest_rebin_batch: usize,
    /// Reference-expansion bounds for this estate's consolidation and defrag renderings.
    pub reference_expansion_limits: context_distill_lib::complete_content::ReferenceExpansionLimits,
}

impl Default for DutyLimits {
    fn default() -> Self {
        Self {
            fact_extraction_batch: 16,
            subject_backfill_batch: 32,
            fact_source_lease_seconds: 120,
            anomaly_sweep_chests: 8,
            chest_rebin_batch: 1,
            // Used only without host-installed limits, matching the settings defaults.
            reference_expansion_limits: context_distill_lib::complete_content::ReferenceExpansionLimits::from_settings(
                &moot_product_identity::settings::ProductSettings::default()),
        }
    }
}

impl DutyLimits {
    /// Copies the product settings module's `duties` and `context_distill` limits.
    pub fn from_settings(settings: &moot_product_identity::settings::ProductSettings) -> Self {
        Self {
            fact_extraction_batch: settings.duty_fact_extraction_batch.max(1),
            subject_backfill_batch: settings.duty_subject_backfill_batch.max(1),
            fact_source_lease_seconds: settings.duty_fact_source_lease_seconds.max(1),
            anomaly_sweep_chests: settings.duty_anomaly_sweep_chests.max(1),
            chest_rebin_batch: settings.duty_chest_rebin_batch.max(1),
            reference_expansion_limits: context_distill_lib::complete_content::ReferenceExpansionLimits::from_settings(settings),
        }
    }
}
