// settings/product_settings_default.rs — the values an empty `config.json` gives.

use super::{ProductSettings, DEFAULT_MODELS_RELEASE_CATALOG};

/// The values an empty `{}` file gives: `None` for every optional field,
/// the `context_distill`, `duties` and `mootai` defaults, and
/// `DEFAULT_MODELS_RELEASE_CATALOG`. Written out by hand because a derived
/// `Default` would set the integer limits to zero and the catalog URL to
/// empty.
impl Default for ProductSettings {
    fn default() -> Self {
        Self {
            daemon_stats_store: None,
            fact_extraction_native_package: None,
            fact_extraction_onnx_asset: None,
            fact_extraction_tokenizer: None,
            fact_extraction_model_version: None,
            context_distill_reference_expansion_max_bytes: 8_388_608,
            context_distill_reference_expansion_max_ratio: 64,
            duty_fact_extraction_batch: 16,
            duty_subject_backfill_batch: 32,
            duty_fact_source_lease_seconds: 120,
            duty_fact_extraction_cadence_seconds: 3600,
            duty_anomaly_sweep_chests: 8,
            duty_chest_rebin_batch: 1,
            mootai_idle_seconds: 120,
            mootai_maximum_requests: 256,
            signal_log: None,
            signal_log_run: None,
            models_release_catalog: DEFAULT_MODELS_RELEASE_CATALOG.to_owned(),
        }
    }
}
