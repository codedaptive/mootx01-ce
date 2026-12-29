// codechi:test rit
//! `moot_update_memory` `mutation=set_subject`: padding is trimmed before the
//! 120-cluster contract, and whitespace-only or oversize subjects are refused.

use std::collections::BTreeMap;
use crate::test_support;
use test_support::SelectedV2Session;
use unicode_segmentation::UnicodeSegmentation;

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::JsonValue;

use super::support::{capture_without_subject, error_detail, error_path, is_success};

#[test]
fn set_subject_trims_padding_before_accepting_120_clusters() {
    let subject = "e\u{0301}".repeat(120);
    assert_eq!(UnicodeSegmentation::graphemes(subject.as_str(), true).count(), 120);
    assert_eq!(subject.chars().count(), 240);
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let id = capture_without_subject(&session, "needs a trimmed subject", "subject-tests");
    let result = session.call(
        "moot_update_memory",
        &args!["memory_id" => id.as_str(), "mutation" => "set_subject",
               "subject" => format!(" \t\n{subject}\r\n ")],
    );
    assert!(result.is_ok(), "120 clusters with padding must be accepted; got: {result:?}");
    let updated = result.unwrap();
    assert!(is_success(&updated), "got: {updated:?}");
    let fetched = session.call("moot_memory_get", &args!["memory_id" => id.as_str()])
        .expect("memory_get must succeed after set_subject");
    assert!(is_success(&fetched), "got: {fetched:?}");
    let rows = fetched["structuredContent"]["data"]["memories"].as_array()
        .expect("memory_get must return structured memories");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["subject"].as_str(), Some(subject.as_str()));
}

#[test]
fn set_subject_refuses_121_clusters_after_trimming() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let id = capture_without_subject(&session, "needs a subject", "subject-tests");
    let subject = "e\u{0301}".repeat(121);
    let err = session.call(
        "moot_update_memory",
        &args!["memory_id" => id.as_str(), "mutation" => "set_subject",
               "subject" => format!(" \t\n{subject}\r\n ")],
    ).expect_err("121 trimmed clusters must be a JSON-RPC error");
    assert_eq!(err.code, -32602);
    assert_eq!(error_path(&err), "$.subject");
    assert_eq!(error_detail(&err), "Argument 'subject' exceeds the subject length contract.");
}

#[test]
fn set_subject_refuses_whitespace_only() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let id = capture_without_subject(&session, "needs a subject", "subject-tests");
    let err = session.call(
        "moot_update_memory",
        &args!["memory_id" => id.as_str(), "mutation" => "set_subject", "subject" => " \t\r\n "],
    ).expect_err("whitespace-only subject must be a JSON-RPC error");
    assert_eq!(err.code, -32602);
    assert_eq!(error_path(&err), "$.subject");
    assert_eq!(error_detail(&err), "Argument 'subject' must not be empty.");
}

#[test]
fn set_subject_oversize_returns_contract_error() {
    // set_subject contract violations remain typed invalid-argument faults.
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let id = capture_without_subject(&session, "needs a subject", "subject-tests");
    let n = locus_kit::drawer_store::SUBJECT_LENGTH_CONTRACT + 1;
    let oversize: String = "y".repeat(n);
    let err = session.call(
        "moot_update_memory",
        &args!["memory_id" => id.as_str(),
               "mutation" => "set_subject",
               "subject" => oversize.as_str()],
    )
    .expect_err("oversize set_subject must be rejected by selected v2");
    assert_eq!(err.code, -32602, "got: {err:?}");
    assert_eq!(error_path(&err), "$.subject", "got: {err:?}");
}

/// moot_update_memory with mutation=set_subject ACCEPTS the 120-cluster/240-
/// scalar subject. This is the only fixture that tells the two rules apart.
#[test]
fn set_subject_via_update_accepts_120_cluster_subject() {
    let subject: String = "e\u{0301}".repeat(120); // 120 clusters, 240 scalars
    assert_eq!(subject.chars().count(), 240);
    assert_eq!(UnicodeSegmentation::graphemes(subject.as_str(), true).count(), 120);

    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let id = capture_without_subject(&session, "needs a subject", "subject-tests");
    let result = session.call(
        "moot_update_memory",
        &args!["memory_id" => id.as_str(),
               "mutation" => "set_subject",
               "subject" => subject.as_str()],
    );
    assert!(result.is_ok(),
        "120-cluster/240-scalar subject must be accepted by set_subject; got: {result:?}");
}

/// moot_update_memory with mutation=set_subject REFUSES the 121-cluster/242-
/// scalar subject with code -32602 at path $.subject.
#[test]
fn set_subject_via_update_refuses_121_cluster_subject() {
    let oversize: String = "e\u{0301}".repeat(121); // 121 clusters, 242 scalars
    assert_eq!(oversize.chars().count(), 242);
    assert_eq!(UnicodeSegmentation::graphemes(oversize.as_str(), true).count(), 121);

    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let id = capture_without_subject(&session, "needs a subject", "subject-tests");
    let err = session.call(
        "moot_update_memory",
        &args!["memory_id" => id.as_str(),
               "mutation" => "set_subject",
               "subject" => oversize.as_str()],
    )
    .expect_err("121-cluster subject must be rejected by set_subject");
    assert_eq!(err.code, -32602, "got: {err:?}");
    assert_eq!(error_path(&err), "$.subject", "got: {err:?}");
}
