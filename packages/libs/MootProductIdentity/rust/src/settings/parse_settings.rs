// settings/parse_settings.rs — parse the settings JSON text.

use super::{ProductSettings, DEFAULT_MODELS_RELEASE_CATALOG};

/// Parse the settings JSON string. Text the readability rule refuses, and text
/// that does not parse, both read as the defaults. Separated so unit tests in
/// this crate can drive it directly.
pub(crate) fn parse_settings(json: &str) -> ProductSettings {
    // The rule's verdict decides, not the parse alone: serde_json reads some text
    // the rule refuses (a repeated key, for one, keeping its last value).
    let root: serde_json::Value = match serde_json::from_str(json) {
        Ok(v) if crate::config_json::is_readable(json.as_bytes()) => v,
        _ => return ProductSettings::default(),
    };
    let daemon_stats_store = root
        .get("daemon")
        .and_then(|d| d.get("stats_store"))
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_owned);

    let fe = root.get("fact_extraction");
    let fact_extraction_native_package = fe
        .and_then(|fe| fe.get("native_package")).and_then(|v| v.as_str())
        .filter(|s| !s.is_empty()).map(str::to_owned);
    let fact_extraction_onnx_asset = fe
        .and_then(|fe| fe.get("onnx_asset"))
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let fact_extraction_tokenizer = fe
        .and_then(|fe| fe.get("tokenizer"))
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let fact_extraction_model_version = fe
        .and_then(|fe| fe.get("model_version"))
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_owned);

    // `duties.*` — batch limits, the fact source lease and the cadence. A
    // non-positive or malformed value keeps the default.
    let duties = root.get("duties");
    let duty_positive = |key: &str, fallback: u64| -> u64 {
        duties.and_then(|v| v.get(key)).and_then(|v| v.as_i64())
            .filter(|v| *v > 0).map(|v| v as u64).unwrap_or(fallback)
    };
    // `mootai.*` — the mootai child's limits, read by the same rule as
    // `duties.*`: a non-positive or malformed value keeps the default.
    let mootai = root.get("mootai");
    let mootai_positive = |key: &str, fallback: u64| -> u64 {
        mootai.and_then(|v| v.get(key)).and_then(|v| v.as_i64())
            .filter(|v| *v > 0).map(|v| v as u64).unwrap_or(fallback)
    };
    let distill = root.get("context_distill");
    let distill_positive = |key: &str, fallback: usize| -> usize {
        distill.and_then(|v| v.get(key)).and_then(|v| v.as_i64())
            .filter(|v| *v > 0).map(|v| v as usize).unwrap_or(fallback)
    };
    ProductSettings {
        context_distill_reference_expansion_max_bytes: distill_positive("reference_expansion_max_bytes", 8_388_608),
        context_distill_reference_expansion_max_ratio: distill_positive("reference_expansion_max_ratio", 64),
        daemon_stats_store,
        fact_extraction_native_package,
        fact_extraction_onnx_asset,
        fact_extraction_tokenizer,
        fact_extraction_model_version,
        duty_fact_extraction_batch: duty_positive("fact_extraction_batch", 16) as usize,
        duty_subject_backfill_batch: duty_positive("subject_backfill_batch", 32) as usize,
        duty_fact_source_lease_seconds: duty_positive("fact_source_lease_seconds", 120),
        duty_fact_extraction_cadence_seconds: duty_positive("fact_extraction_cadence_seconds", 3600),
        duty_anomaly_sweep_chests: duty_positive("anomaly_sweep_chests", 8) as usize,
        duty_chest_rebin_batch: duty_positive("chest_rebin_batch", 1) as usize,
        mootai_idle_seconds: mootai_positive("idle_seconds", 120),
        mootai_maximum_requests: mootai_positive("maximum_requests", 256),
        signal_log: root.get("signal_log").and_then(|v| v.as_str()).filter(|s| !s.is_empty()).map(String::from),
        signal_log_run: root.get("signal_log_run").and_then(|v| v.as_str()).filter(|s| !s.is_empty()).map(String::from),
        models_release_catalog: root.get("models").and_then(|m| m.get("release_catalog")).and_then(|v| v.as_str())
            .filter(|s| !s.is_empty()).unwrap_or(DEFAULT_MODELS_RELEASE_CATALOG).to_owned(),
    }
}
