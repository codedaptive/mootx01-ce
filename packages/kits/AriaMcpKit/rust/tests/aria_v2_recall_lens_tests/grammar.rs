// codechi:test rit
//! The frozen recall and lens argument grammars: exact keys and types, the
//! read-only target identities, the direct recipe adapters and the
//! free-association seed.

use aria_mcp::v2::recall_lens::*;
use serving_lib::JsonValue;

use super::support::{arguments, uuid, ESTATE, MEMORY};

#[test]
fn frozen_recall_and_lens_grammars_preserve_exact_keys_and_types() {
    let precise = V2RecallLensRequest::decode(
        V2RecallLensOperation::RecallPrecise,
        &arguments([
            ("query", JsonValue::String("exact evidence".to_owned())),
            ("limit", JsonValue::Integer(5)),
            ("composition", JsonValue::String("text".to_owned())),
            ("estate_id", JsonValue::String(ESTATE.to_owned())),
        ]),
    )
    .unwrap();
    assert_eq!(
        precise.values.get("limit"),
        Some(&V2RecallLensValue::Integer(5))
    );

    let association = V2RecallLensRequest::decode(
        V2RecallLensOperation::LensFreeAssociation,
        &arguments([
            ("wing", JsonValue::String("Memory".to_owned())),
            ("seed_memory_id", JsonValue::String(MEMORY.to_owned())),
            ("walkLength", JsonValue::String("10000".to_owned())),
        ]),
    )
    .unwrap();
    assert_eq!(
        association.values.get("seed_memory_id"),
        Some(&V2RecallLensValue::Uuid(uuid(MEMORY)))
    );

    let unknown = V2RecallLensRequest::decode(
        V2RecallLensOperation::LensFreeAssociation,
        &arguments([
            ("wing", JsonValue::String("Memory".to_owned())),
            ("seedDrawerID", JsonValue::String(MEMORY.to_owned())),
        ]),
    )
    .unwrap_err();
    assert_eq!(unknown.path, "$.seedDrawerID");

    let non_positive = V2RecallLensRequest::decode(
        V2RecallLensOperation::LensConcepts,
        &arguments([("limit", JsonValue::Integer(0))]),
    )
    .unwrap_err();
    assert_eq!(non_positive.path, "$.limit");
}

#[test]
fn every_target_identity_is_read_only_and_never_routes_to_a_v1_name() {
    let operations = [
        V2RecallLensOperation::ListLenses,
        V2RecallLensOperation::ListRecipes,
        V2RecallLensOperation::RecallPrecise,
        V2RecallLensOperation::RecallTemporal,
        V2RecallLensOperation::RecallConnected,
        V2RecallLensOperation::RecallShaped,
        V2RecallLensOperation::RecallDistilled,
        V2RecallLensOperation::RecallVague,
        V2RecallLensOperation::RecallWalk,
        V2RecallLensOperation::LensKeystones,
        V2RecallLensOperation::LensConstellation,
        V2RecallLensOperation::LensFreeAssociation,
        V2RecallLensOperation::LensThemeWeather,
        V2RecallLensOperation::LensLatentThemes,
        V2RecallLensOperation::LensBias,
        V2RecallLensOperation::LensDrift,
        V2RecallLensOperation::LensNodeMotion,
        V2RecallLensOperation::LensCohesion,
        V2RecallLensOperation::LensContradiction,
        V2RecallLensOperation::LensTrustSynthesis,
        V2RecallLensOperation::LensPartialCue,
        V2RecallLensOperation::LensAnticipate,
        V2RecallLensOperation::LensSuccessors,
        V2RecallLensOperation::LensOverlap,
        V2RecallLensOperation::LensDivergence,
        V2RecallLensOperation::LensAssociations,
        V2RecallLensOperation::LensConcepts,
        V2RecallLensOperation::LensApriori,
        V2RecallLensOperation::LensMoment,
        V2RecallLensOperation::LensRhythm,
        V2RecallLensOperation::LensPrecedence,
        V2RecallLensOperation::LensComplexity,
    ];
    assert_eq!(operations.len(), 32);
    assert!(operations
        .iter()
        .all(|operation| operation.effect_is_read()));
    assert!(operations
        .iter()
        .all(|operation| operation.tool_name().starts_with("moot_")));
}

#[test]
fn six_direct_recipe_adapters_keep_the_frozen_argument_grammar() {
    for operation in [
        V2RecallLensOperation::RecallTemporal,
        V2RecallLensOperation::RecallConnected,
        V2RecallLensOperation::RecallShaped,
        V2RecallLensOperation::RecallDistilled,
        V2RecallLensOperation::RecallVague,
        V2RecallLensOperation::RecallWalk,
    ] {
        let request = V2RecallLensRequest::decode(
            operation,
            &arguments([
                ("query", JsonValue::String("typed direct recall".to_owned())),
                ("limit", JsonValue::Integer(3)),
            ]),
        )
        .unwrap();
        assert_eq!(request.operation, operation);
        assert_eq!(
            request.values.get("limit"),
            Some(&V2RecallLensValue::Integer(3))
        );
    }

    let temporal_unknown = V2RecallLensRequest::decode(
        V2RecallLensOperation::RecallTemporal,
        &arguments([
            ("query", JsonValue::String("q".to_owned())),
            ("legacy", JsonValue::Bool(true)),
        ]),
    )
    .unwrap_err();
    assert_eq!(temporal_unknown.path, "$.legacy");
}

/// The free-association seed decodes to canonical lowercase
/// in both ports. Rust parses `seed_memory_id` into a `Uuid`, whose `to_string`
/// the lens lowering (`v2/lens_lower/free_association.rs` `free_association`) passes to the walk
/// unchanged. This pins the decode; the lowering is a pass-through.
#[test]
fn free_association_seed_decodes_to_the_lowercase_uuid() {
    let request = V2RecallLensRequest::decode(
        V2RecallLensOperation::LensFreeAssociation,
        &arguments([
            ("wing", JsonValue::String("Memory".to_owned())),
            ("seed_memory_id", JsonValue::String("2A2B2C2D-2222-4222-8222-22222222222A".to_owned())),
        ]),
    )
    .unwrap();
    let Some(V2RecallLensValue::Uuid(seed)) = request.values.get("seed_memory_id") else {
        panic!("seed_memory_id decodes to a Uuid: {:?}", request.values.get("seed_memory_id"));
    };
    assert_eq!(seed.to_string(), "2a2b2c2d-2222-4222-8222-22222222222a");
}
