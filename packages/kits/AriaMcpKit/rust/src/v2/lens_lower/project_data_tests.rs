// codechi:test rit
//! Tests of `project_data`'s operation schemas.

use std::collections::BTreeMap;

use serving_lib::JsonValue;
use crate::v2::recall_lens::{V2RecallLensOperation, V2RecallLensResult};

use super::{project_data, row};

#[test]
fn cohesion_projection_has_only_typed_summary_fields() {
    let projected = row([
        ("considered", JsonValue::Integer(4)),
        (
            "outlier_memory_ids",
            JsonValue::Array(vec![JsonValue::String("memory-1".to_owned())]),
        ),
    ]);

    assert_eq!(projected.get("considered"), Some(&JsonValue::Integer(4)));
    assert!(matches!(
        projected.get("outlier_memory_ids"),
        Some(JsonValue::Array(values)) if values == &vec![JsonValue::String("memory-1".to_owned())]
    ));
    assert!(!projected.contains_key("text"));
    assert!(!projected.contains_key("content"));

    let result = V2RecallLensResult {
        operation: V2RecallLensOperation::LensCohesion,
        rows: vec![projected],
    };
    assert_eq!(
        project_data(&result),
        Ok(serde_json::json!({"considered":4,"outliers":["memory-1"]}))
    );
}

#[test]
fn concepts_projection_keeps_structural_receipt_fields() {
    let result = V2RecallLensResult {
        operation: V2RecallLensOperation::LensConcepts,
        rows: vec![row([
            (
                "concepts",
                JsonValue::Array(vec![JsonValue::Object(row([
                    (
                        "intent",
                        JsonValue::Array(vec![JsonValue::String(
                            "locus.kind=prose".to_owned(),
                        )]),
                    ),
                    (
                        "extentDrawerIDs",
                        JsonValue::Array(vec![JsonValue::String("memory-1".to_owned())]),
                    ),
                    ("support", JsonValue::Integer(1)),
                    ("stability", JsonValue::Null),
                ]))]),
            ),
            ("drawer_count", JsonValue::Integer(1)),
            (
                "cover_deltas",
                JsonValue::Array(vec![JsonValue::Object(row([
                    (
                        "lowerIntent",
                        JsonValue::Array(vec![JsonValue::String(
                            "locus.kind=prose".to_owned(),
                        )]),
                    ),
                    (
                        "addedAttributes",
                        JsonValue::Array(vec![JsonValue::String(
                            "locus.room=study".to_owned(),
                        )]),
                    ),
                ]))]),
            ),
            ("implications", JsonValue::Array(vec![])),
            ("implications_truncated", JsonValue::Bool(false)),
        ])],
    };

    assert_eq!(
        project_data(&result),
        Ok(serde_json::json!({
            "concepts":[{"intent":["locus.kind=prose"],"extentDrawerIDs":["memory-1"],"support":1}],
            "drawerCount":1,
            "coverDeltas":[{"lowerIntent":["locus.kind=prose"],"addedAttributes":["locus.room=study"]}],
            "implications":[],
            "implicationsTruncated":false
        }))
    );
}

#[test]
fn added_lower_projections_keep_the_frozen_operation_schemas() {
    let theme_weather = V2RecallLensResult {
        operation: V2RecallLensOperation::LensThemeWeather,
        rows: vec![row([
            ("category", JsonValue::String("study".to_owned())),
            ("momentum", JsonValue::Double(0.5)),
        ])],
    };
    assert_eq!(
        project_data(&theme_weather),
        Ok(serde_json::json!({"weather":[{"category":"study","momentum":0.5}]}))
    );

    let latent_themes = V2RecallLensResult {
        operation: V2RecallLensOperation::LensLatentThemes,
        rows: vec![row([
            ("k", JsonValue::Integer(1)),
            (
                "loadings",
                JsonValue::Array(vec![JsonValue::Object(row([
                    ("label", JsonValue::String("room:study".to_owned())),
                    ("dominantTheme", JsonValue::Integer(0)),
                ]))]),
            ),
        ])],
    };
    assert_eq!(
        project_data(&latent_themes),
        Ok(serde_json::json!({"k":1,"loadings":[{"label":"room:study","dominantTheme":0}]}))
    );

    let drift = V2RecallLensResult {
        operation: V2RecallLensOperation::LensDrift,
        rows: vec![row([
            ("before_count", JsonValue::Integer(2)),
            ("after_count", JsonValue::Integer(3)),
            (
                "drift",
                JsonValue::Object(row([
                    ("jensenShannon", JsonValue::Double(0.25)),
                    ("klDivergence", JsonValue::Double(0.5)),
                ])),
            ),
        ])],
    };
    assert_eq!(
        project_data(&drift),
        Ok(
            serde_json::json!({"beforeCount":2,"afterCount":3,"drift":{"jensenShannon":0.25,"klDivergence":0.5}})
        )
    );

    // Trust synthesis: admissible row carries all dense fields.
    let mut trust_ranked_obj: BTreeMap<String, JsonValue> = BTreeMap::new();
    trust_ranked_obj.insert("id".to_owned(), JsonValue::String("memory-1".to_owned()));
    trust_ranked_obj.insert("subject".to_owned(), JsonValue::String("a subject".to_owned()));
    trust_ranked_obj.insert("best_span".to_owned(), JsonValue::String("body content".to_owned()));
    trust_ranked_obj.insert("event_time".to_owned(), JsonValue::String("2024-01-01T00:00:00Z".to_owned()));
    let trust = V2RecallLensResult {
        operation: V2RecallLensOperation::LensTrustSynthesis,
        rows: vec![row([
            (
                "context",
                JsonValue::Object(row([
                    ("summary", JsonValue::String("summary".to_owned())),
                    ("patterns", JsonValue::Array(vec![])),
                    ("successRate", JsonValue::Double(1.0)),
                    ("averageReward", JsonValue::Double(0.0)),
                    ("recommendations", JsonValue::Array(vec![])),
                    ("keyInsights", JsonValue::Array(vec![])),
                ])),
            ),
            (
                "ranked_ids",
                JsonValue::Array(vec![JsonValue::Object(trust_ranked_obj)]),
            ),
            ("high_trust_count", JsonValue::Integer(1)),
        ])],
    };
    assert_eq!(
        project_data(&trust),
        Ok(
            serde_json::json!({"context":{"summary":"summary","patterns":[],"successRate":1.0,"averageReward":0.0,"recommendations":[],"keyInsights":[]},"rankedIDs":[{"id":"memory-1","subject":"a subject","bestSpan":"body content","eventTime":"2024-01-01T00:00:00Z"}],"highTrustCount":1})
        )
    );

    // Trust synthesis: gated row carries only id (no dense fields).
    let mut gated_obj: BTreeMap<String, JsonValue> = BTreeMap::new();
    gated_obj.insert("id".to_owned(), JsonValue::String("gated-1".to_owned()));
    let trust_gated = V2RecallLensResult {
        operation: V2RecallLensOperation::LensTrustSynthesis,
        rows: vec![row([
            (
                "context",
                JsonValue::Object(row([
                    ("summary", JsonValue::String("s".to_owned())),
                    ("patterns", JsonValue::Array(vec![])),
                    ("successRate", JsonValue::Double(0.0)),
                    ("averageReward", JsonValue::Double(0.0)),
                    ("recommendations", JsonValue::Array(vec![])),
                    ("keyInsights", JsonValue::Array(vec![])),
                ])),
            ),
            (
                "ranked_ids",
                JsonValue::Array(vec![JsonValue::Object(gated_obj)]),
            ),
            ("high_trust_count", JsonValue::Integer(0)),
        ])],
    };
    assert_eq!(
        project_data(&trust_gated),
        Ok(
            serde_json::json!({"context":{"summary":"s","patterns":[],"successRate":0.0,"averageReward":0.0,"recommendations":[],"keyInsights":[]},"rankedIDs":[{"id":"gated-1"}],"highTrustCount":0})
        )
    );

    let partial_cue = V2RecallLensResult {
        operation: V2RecallLensOperation::LensPartialCue,
        rows: vec![row([
            ("memory_id", JsonValue::String("memory-2".to_owned())),
            (
                "event_time",
                JsonValue::String("2026-09-08T00:00:00Z".to_owned()),
            ),
            ("score", JsonValue::Double(0.75)),
        ])],
    };
    assert_eq!(
        project_data(&partial_cue),
        Ok(
            serde_json::json!({"results":[{"id":"memory-2","eventTime":"2026-09-08T00:00:00Z","score":0.75}]})
        )
    );

    let anticipate = V2RecallLensResult {
        operation: V2RecallLensOperation::LensAnticipate,
        rows: vec![row([
            ("action", JsonValue::Integer(1)),
            ("success_rate", JsonValue::Double(0.8)),
            ("count", JsonValue::Integer(4)),
        ])],
    };
    assert_eq!(
        project_data(&anticipate),
        Ok(serde_json::json!({"actions":[{"action":1,"successRate":0.8,"count":4}]}))
    );
}
