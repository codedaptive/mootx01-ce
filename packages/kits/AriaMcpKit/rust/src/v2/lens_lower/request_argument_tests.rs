// codechi:test rit
//! Tests of the lens argument decoders.

use std::collections::BTreeMap;

use locus_kit::drawer_operational::ContentKind;

use serving_lib::JsonValue;
use crate::v2::recall_lens::{V2RecallLensOperation, V2RecallLensRequest, V2RecallLensValue};

use super::{content_kind, parse_iso8601_millis, reference, string_limit, RESULT_LIMIT, WALK_LENGTH_LIMIT};

#[test]
fn string_lens_limits_keep_v2_grammar_and_lower_engine_bounds() {
    let mut values = BTreeMap::new();
    values.insert(
        "topK".to_owned(),
        V2RecallLensValue::String("900".to_owned()),
    );
    values.insert(
        "walkLength".to_owned(),
        V2RecallLensValue::String("100001".to_owned()),
    );
    let request = V2RecallLensRequest {
        operation: V2RecallLensOperation::LensKeystones,
        estate_id: None,
        values,
    };

    assert_eq!(
        string_limit(&request, "topK", 5, RESULT_LIMIT),
        Ok(RESULT_LIMIT)
    );
    assert_eq!(
        string_limit(&request, "walkLength", 10_000, WALK_LENGTH_LIMIT),
        Ok(WALK_LENGTH_LIMIT)
    );
}

#[test]
fn bias_reference_stays_typed_until_the_lower_engine_receives_it() {
    let mut reference_entry = BTreeMap::new();
    reference_entry.insert("label".to_owned(), JsonValue::String("study".to_owned()));
    reference_entry.insert("mass".to_owned(), JsonValue::Double(0.75));
    let request = V2RecallLensRequest {
        operation: V2RecallLensOperation::LensBias,
        estate_id: None,
        values: BTreeMap::from([(
            "reference".to_owned(),
            V2RecallLensValue::Array(vec![JsonValue::Object(reference_entry)]),
        )]),
    };

    assert_eq!(reference(&request), Ok(vec![("study".to_owned(), 0.75)]));
}

#[test]
fn drift_timestamp_and_anticipate_kind_stay_in_the_typed_lane() {
    assert_eq!(
        parse_iso8601_millis("2026-09-08T00:00:00.125Z"),
        Some(1_788_825_600_125)
    );
    // The accept set: a zone is required and an offset is applied.
    assert_eq!(parse_iso8601_millis("2026-09-08T00:00:00"), None);
    assert_eq!(parse_iso8601_millis("2026-09-08T05:00:00+05:00"), Some(1_788_825_600_000));
    assert_eq!(content_kind("code"), Ok(ContentKind::Code));
    assert_eq!(content_kind("unknown"), Err(()));
}
