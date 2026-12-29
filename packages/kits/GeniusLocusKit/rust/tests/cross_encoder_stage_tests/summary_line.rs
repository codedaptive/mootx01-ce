// codechi:test zit
// The report's `summary_line()` encoding for an applied and a degraded report.

use genius_locus_kit::cross_encoder_stage::{reason, CrossEncoderReport, CrossEncoderStatus};

/// Pins the full `summary_line()` format for an `Applied` report with every
/// optional field present. Mirrors Swift `CrossEncoderStageTests.summaryLineEncodesAllAppliedFields`.
/// Constructed with fixed values so the assertion is byte-identical regardless of run context.
#[test]
fn summary_line_encodes_all_applied_fields() {
    let report = CrossEncoderReport {
        status: CrossEncoderStatus::Applied,
        requested: true,
        reason: Some("explicit".to_string()),
        profile_id: "ms-marco-minilm-l6-cross-v1".to_string(),
        model_version: Some("233902d25c440f23af6f7d6e94d2946bac0bee0a".to_string()),
        backend: Some("fake".to_string()),
        pool: 50,
        head: 30,
        spans: 3,
        scored: 30,
        cold_load: true,
        stage_millis: Some(42),
        strict_transcript: None,
        effort: None,
        candidate_pick: None,
    };
    assert_eq!(
        report.summary_line(),
        "cross_encoder: applied profile=ms-marco-minilm-l6-cross-v1 reason=explicit backend=fake pool=50 head=30 scored=30 cold_load ms=42"
    );
}

/// Pins the full `summary_line()` format for a `Degraded` report.
/// Mirrors the Swift twin: backend=nil, pool/head/spans all zero.
#[test]
fn summary_line_encodes_degraded_report() {
    let report = CrossEncoderReport {
        status: CrossEncoderStatus::Degraded,
        requested: true,
        reason: Some(reason::MODEL_UNAVAILABLE.to_string()),
        profile_id: "ms-marco-minilm-l6-cross-v1".to_string(),
        model_version: None,
        backend: None,
        pool: 0,
        head: 0,
        spans: 0,
        scored: 0,
        cold_load: false,
        stage_millis: None,
        strict_transcript: None,
        effort: None,
        candidate_pick: None,
    };
    assert_eq!(
        report.summary_line(),
        "cross_encoder: degraded profile=ms-marco-minilm-l6-cross-v1 reason=model_unavailable"
    );
}
