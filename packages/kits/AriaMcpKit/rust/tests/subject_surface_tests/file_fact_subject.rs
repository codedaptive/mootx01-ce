// codechi:test rit
//! `moot_file_fact` subject contract: an oversize subject is a typed
//! invalid-argument fault.

use std::collections::BTreeMap;
use crate::test_support;
use test_support::SelectedV2Session;

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::JsonValue;

use super::support::{error_detail, error_path};

// ---------------------------------------------------------------------------
// 5. moot_file_fact subject contract
// ---------------------------------------------------------------------------

#[test]
fn file_fact_oversize_subject_returns_contract_error() {
    // Twin of Swift `fileFactOversizeSubjectReturnsContractError`
    // (`Tests/AriaMCPTests/SubjectSurfaceTests+FileFact.swift`): both ports
    // refuse an oversize subject with the same code, path and text.
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let n = locus_kit::drawer_store::SUBJECT_LENGTH_CONTRACT + 1;
    let oversize: String = "x".repeat(n);
    let err = session.call(
        "moot_file_fact",
        &args!["subject" => oversize.as_str(),
               "predicate" => "worksAt",
               "object" => "Acme"],
    )
    .expect_err("oversize fact subject must be rejected by selected v2");
    assert_eq!(err.code, -32602, "got: {err:?}");
    assert_eq!(error_path(&err), "$.subject", "got: {err:?}");
    // En dash U+2013; 120 is the subject length contract.
    assert_eq!(
        error_detail(&err),
        "Argument 'subject' must contain 1\u{2013}120 characters.",
        "got: {err:?}"
    );
}
