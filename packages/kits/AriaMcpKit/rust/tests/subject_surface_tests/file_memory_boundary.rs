// codechi:test rit
//! `moot_file_memory` requires `subject`: missing, empty and oversize subjects
//! are typed invalid-argument faults, and the length contract counts grapheme
//! clusters.

use std::collections::BTreeMap;
use crate::test_support;
use test_support::SelectedV2Session;
use unicode_segmentation::UnicodeSegmentation;

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::JsonValue;

use super::support::{error_detail, error_path, is_success};

// ---------------------------------------------------------------------------
// 1. Boundary requirement
// ---------------------------------------------------------------------------

#[test]
fn file_memory_without_subject_is_rejected_instructively() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let err = session.call(
        "moot_file_memory",
        &args!["content" => "content without a subject", "location" => "subject-tests"],
    )
    .expect_err("missing subject must be rejected");
    assert_eq!(err.code, -32602);
    assert_eq!(err.message, "Missing required argument 'subject'.");
}

#[test]
fn file_memory_oversize_subject_returns_contract_error() {
    // Subject contract violations are typed invalid-argument JSON-RPC faults.
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let n = locus_kit::drawer_store::SUBJECT_LENGTH_CONTRACT + 1;
    let oversize: String = "x".repeat(n);
    let err = session.call(
        "moot_file_memory",
        &args!["content" => "some content",
               "subject" => oversize.as_str(),
               "location" => "subject-tests"],
    )
    .expect_err("oversize subject must be rejected by selected v2");
    assert_eq!(err.code, -32602, "got: {err:?}");
    assert_eq!(error_path(&err), "$.subject", "got: {err:?}");
    assert_eq!(error_detail(&err), "exceeds the subject length contract");
    assert_eq!(err.data.as_ref().unwrap()["correction"], "provide at most 120 grapheme clusters");
}

fn assert_empty_subject_contract_error(subject: &str) {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let oversize = session.call(
        "moot_file_memory",
        &args!["content" => "some content", "subject" => "x".repeat(121), "location" => "subject-tests"],
    ).expect_err("oversize subject must be rejected");
    let err = session.call(
        "moot_file_memory",
        &args!["content" => "some content", "subject" => subject, "location" => "subject-tests"],
    ).expect_err("empty subject must be rejected");
    assert_eq!(err.code, -32602);
    assert_eq!(error_path(&err), "$.subject");
    assert_eq!(error_detail(&err), "exceeds the subject length contract");
    assert_eq!(err.data.as_ref().unwrap()["correction"], "provide at most 120 grapheme clusters");
    assert_eq!(err.message, oversize.message);
    assert_eq!(err.data, oversize.data);
}

#[test]
fn file_memory_empty_subject_returns_contract_error() {
    assert_empty_subject_contract_error("");
}

#[test]
fn file_memory_whitespace_subject_returns_contract_error() {
    assert_empty_subject_contract_error("   ");
}

#[test]
fn file_memory_empty_content_and_location_keep_nonempty_errors() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    for key in ["content", "location"] {
        for empty in ["", "   "] {
            let mut arguments = args!["content" => "some content", "subject" => "a subject", "location" => "subject-tests"];
            arguments.insert(key.to_owned(), JsonValue::try_from(serde_json::json!(empty)).unwrap());
            let err = session.call("moot_file_memory", &arguments)
                .expect_err("empty content or location must be rejected");
            assert_eq!(err.code, -32602);
            assert_eq!(error_path(&err), format!("$.{key}"));
            assert_eq!(error_detail(&err), format!("Argument '{key}' must not be empty."));
            assert!(err.data.as_ref().unwrap()["correction"].is_null());
        }
    }
}

/// The subject contract is 120 grapheme CLUSTERS, the same unit Swift's
/// String.count returns. A subject of 120 clusters carrying 240 scalars
/// is ACCEPTED. This is the discriminating fixture: it would be REFUSED under a
/// scalar rule and is ACCEPTED under the cluster rule. An ASCII-only
/// fixture proves nothing — it is 120 under both rules.
#[test]
fn subject_length_counts_grapheme_clusters_not_scalars() {
    let subject: String = "e\u{0301}".repeat(120); // 120 clusters, 240 scalars
    assert_eq!(subject.chars().count(), 240);
    assert_eq!(UnicodeSegmentation::graphemes(subject.as_str(), true).count(), 120);

    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let result = session.call(
        "moot_file_memory",
        &args!["content" => "some content",
               "subject" => subject.as_str(),
               "location" => "subject-tests"],
    );
    assert!(result.is_ok(),
        "120-cluster/240-scalar subject must be accepted through moot_file_memory; got: {result:?}");
}

/// The 121-cluster/242-scalar subject is refused through moot_file_memory
/// with code -32602 at path $.subject. This test holds the ceiling: a subject
/// of 121 clusters is over the limit whether the rule counts clusters or
/// scalars, so it does not by itself distinguish the two rules. The test that
/// discriminates them is `subject_length_counts_grapheme_clusters_not_scalars`,
/// which asserts that the 120-cluster/240-scalar subject is accepted.
#[test]
fn file_memory_subject_121_clusters_is_refused() {
    let oversize: String = "e\u{0301}".repeat(121); // 121 clusters, 242 scalars
    assert_eq!(oversize.chars().count(), 242);
    assert_eq!(UnicodeSegmentation::graphemes(oversize.as_str(), true).count(), 121);

    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let err = session.call(
        "moot_file_memory",
        &args!["content" => "some content",
               "subject" => oversize.as_str(),
               "location" => "subject-tests"],
    )
    .expect_err("121-cluster subject must be rejected by moot_file_memory");
    assert_eq!(err.code, -32602, "got: {err:?}");
    assert_eq!(error_path(&err), "$.subject", "got: {err:?}");
}

#[test]
fn file_memory_with_subject_succeeds() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let result = session.call(
        "moot_file_memory",
        &args!["content" => "The quarterly planning meeting moved to Thursday.",
               "subject" => "Quarterly planning moved to Thursday.",
               "location" => "subject-tests"],
    )
    .expect("file_memory with subject must succeed");
    assert!(is_success(&result), "got: {result:?}");
    assert!(result["structuredContent"]["data"]["memory_id"].is_string());
}
