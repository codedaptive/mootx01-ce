// settings/product_settings.rs — the parsed product settings.

/// Parsed product settings. An optional field is `None` when its key is
/// absent, empty or not a string, and the consumer falls back to its
/// computed default. An integer field takes its `Default` value when its
/// key is absent or not a positive integer; `models_release_catalog` takes
/// `DEFAULT_MODELS_RELEASE_CATALOG` when absent or empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductSettings {
    /// Override path for the daemon stats store (`daemon.stats_store`).
    /// `None` means absent in the file; the consumer should use
    /// `<config-dir>/moot-mgr/stats.sqlite` as the default.
    pub daemon_stats_store: Option<String>,

    /// Explicit native extraction package (`fact_extraction.native_package`).
    pub fact_extraction_native_package: Option<String>,
    pub fact_extraction_onnx_asset: Option<String>,
    /// Absolute path to the tokenizer file
    /// (`fact_extraction.tokenizer` in config.json).
    pub fact_extraction_tokenizer: Option<String>,
    /// Model version string used to derive the activation recipe ID so
    /// switching models automatically clears extraction debt estate-wide
    /// (`fact_extraction.model_version` in config.json).
    pub fact_extraction_model_version: Option<String>,
    /// Maximum expanded reference output bytes.
    pub context_distill_reference_expansion_max_bytes: usize,
    /// Maximum reference output/input UTF-8 byte ratio.
    pub context_distill_reference_expansion_max_ratio: usize,

    // ---- duties block (GeniusLocusKit § DUTY_LIFECYCLE) ----
    /// `duties.fact_extraction_batch`: sources per fact-extraction batch (default 16).
    pub duty_fact_extraction_batch: usize,
    /// `duties.subject_backfill_batch`: rows per subject sweep (default 32: one batch of ~10 s Apple calls fits the cadence).
    pub duty_subject_backfill_batch: usize,
    /// `duties.fact_source_lease_seconds`: per-source in-flight fence while a
    /// model call runs (default 120; must exceed the extractor's request timeout).
    pub duty_fact_source_lease_seconds: u64,
    /// `duties.fact_extraction_cadence_seconds`: the resident's Signal 14 period (default 3600).
    pub duty_fact_extraction_cadence_seconds: u64,
    /// `duties.anomaly_sweep_chests`: containers scored per anomaly-sweep batch (default 8).
    pub duty_anomaly_sweep_chests: usize,
    /// `duties.chest_rebin_batch`: rooms re-binned per chest-rebin batch (default 1).
    pub duty_chest_rebin_batch: usize,

    // ---- mootai block: the mootai child's limits ----
    /// `mootai.idle_seconds`: seconds with nothing in flight before the
    /// mootai child exits (default 120).
    pub mootai_idle_seconds: u64,
    /// `mootai.maximum_requests`: answers after which the mootai child is
    /// recycled (default 256).
    pub mootai_maximum_requests: u64,

    // ---- the top-level signal_log keys and the models block ----
    /// Absolute path of the recall signal log (`signal_log` in
    /// config.json): when present, every union-best matrix-aware recall
    /// appends one JSON line per scored candidate (GeniusLocusKit
    /// `recall_signal_log`). Absent or empty → no log.
    pub signal_log: Option<String>,
    /// The run id the signal log's query headers carry (`signal_log_run`
    /// in config.json): the harness's join key with its answer file.
    /// Absent or empty → no run id.
    pub signal_log_run: Option<String>,
    /// `models.release_catalog`: the URL of the release catalog that lists,
    /// per model, the current weights ID, the file URLs, their sha256
    /// values and the minimum app version. This crate only reads the URL;
    /// nothing in it fetches the catalog. `DEFAULT_MODELS_RELEASE_CATALOG`
    /// when absent or empty.
    pub models_release_catalog: String,
}
