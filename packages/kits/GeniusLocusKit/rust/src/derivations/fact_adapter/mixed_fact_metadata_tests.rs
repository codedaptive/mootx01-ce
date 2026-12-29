// codechi:test zit
//! The typed progress checkpoint's rejection metadata and reason vocabulary.

use std::collections::BTreeMap;

use super::fact_rejection_code::fact_rejection_code;
use super::TypedFactProgress;

#[test]
fn old_typed_metadata_defaults_empty_and_reason_vocabulary_is_bounded() {
    let progress:TypedFactProgress=serde_json::from_str(r#"{"candidates":[],"coveredRanges":[],"qualifiedExcludedShapes":{}}"#).unwrap();
    assert!(progress.rejection_reason_counts.is_none());
    let diagnosed=TypedFactProgress {rejection_reason_counts:Some(BTreeMap::from([("invalidCalendarValue".into(),1)])),..progress};
    let encoded=serde_json::to_vec(&diagnosed).unwrap();
    let restored:TypedFactProgress=serde_json::from_slice(&encoded).unwrap();
    assert_eq!(restored.rejection_reason_counts,Some(BTreeMap::from([("invalidCalendarValue".into(),1)])));
    assert_eq!(fact_rejection_code("canonical_InvalidCalendarValue"),"invalidCalendarValue");
    assert_eq!(fact_rejection_code("arbitrary source text"),"other");
    for (wire,code) in [("unavailable","groupFailureUnavailable"),("invalidRequest","groupFailureInvalidRequest"),
        ("inferenceFailed","groupFailureInferenceFailed"),("malformedResponse","groupFailureMalformedResponse"),
        ("needsSubdivision","groupFailureNeedsSubdivision"),("timedOut","groupFailureTimedOut")] {
        assert_eq!(fact_rejection_code(&format!("group_failure:generation:assistant_info:{wire}")),code);
        assert_eq!(fact_rejection_code(&format!("group_failure:other:{wire}")),code);
    }
    assert_eq!(fact_rejection_code("group_failure:generation:other:unknown provider detail"),"other");
    assert_eq!(fact_rejection_code("group_failure:generation:other:timedOut:source text"),"other");
    let persisted=TypedFactProgress {rejection_reason_counts:Some(BTreeMap::from([
        (fact_rejection_code("group_failure:generation:assistant_info:needsSubdivision").into(),1),
        (fact_rejection_code("group_failure:parse:other:malformedResponse").into(),2),
    ])),..Default::default()};
    let restored:TypedFactProgress=serde_json::from_slice(&serde_json::to_vec(&persisted).unwrap()).unwrap();
    assert_eq!(restored.rejection_reason_counts,persisted.rejection_reason_counts);

}
