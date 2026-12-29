// codechi:test rit
use serving_lib::{JSONRPCErrorCode, JsonValue};
use aria_mcp::v2::orchestration::*;

use super::support::{args, id, BRANCH, LOSER};

#[test]
fn requests_are_strict_and_use_frozen_v2_spellings() {
    let request = V2ConfirmMigrationRequest::decode(&args([
        ("winner_branch_id", JsonValue::String(BRANCH.to_owned())),
        ("discard_branch_ids", JsonValue::Array(vec![JsonValue::String(LOSER.to_owned())])),
    ])).unwrap();
    assert_eq!(request.winner_branch_id, Some(id(BRANCH)));
    assert_eq!(request.discard_branch_ids, vec![id(LOSER)]);
    let error = V2ConfirmMigrationRequest::decode(&args([("winnerBranchID", JsonValue::String(BRANCH.to_owned()))])).unwrap_err();
    assert_eq!(error.path, "$.winnerBranchID");
}

/// V-b, wire decode. A discard-only request omits the winner, and the decoder
/// keeps that absence rather than substituting a default.
#[test]
fn discard_only_request_decodes_without_a_winner() {
    let request = V2ConfirmMigrationRequest::decode(&args([
        ("discard_branch_ids", JsonValue::Array(vec![JsonValue::String(LOSER.to_owned())])),
    ])).unwrap();
    assert_eq!(request.winner_branch_id, None);
    assert_eq!(request.discard_branch_ids, vec![id(LOSER)]);
}

/// V-d. A request that names neither a winner nor a non-empty discard list is
/// refused at the discard list with the message the contract fixes. Both the
/// absent list and the empty list take this path.
#[test]
fn confirm_request_without_winner_or_discards_is_refused_at_the_discard_list() {
    let requests = [
        args(Vec::<(&'static str, JsonValue)>::new()),
        args([("discard_branch_ids", JsonValue::Array(Vec::new()))]),
    ];
    for request in &requests {
        let error = V2ConfirmMigrationRequest::decode(request).unwrap_err();
        assert_eq!(error.code, "invalid_argument");
        assert_eq!(error.path, "$.discard_branch_ids");
        assert_eq!(error.message, "Argument 'discard_branch_ids' must be a non-empty array of UUIDs when 'winner_branch_id' is omitted.");
        assert_eq!(error.into_jsonrpc_error().code, JSONRPCErrorCode::INVALID_PARAMS);
    }
}

/// `wing` decodes like the recall operations' scope argument and stays optional.
#[test]
fn synthesize_request_takes_a_wing_scope() {
    let with_wing = V2SynthesizeRequest::decode(&args([
        ("query", JsonValue::String("degree graduated".to_owned())),
        ("wing", JsonValue::String("Alex Calder".to_owned())),
    ])).expect("wing is an accepted key");
    assert_eq!(with_wing.wing.as_deref(), Some("Alex Calder"));
    let without = V2SynthesizeRequest::decode(&args([("query", JsonValue::String("degree graduated".to_owned()))]))
        .expect("wing stays optional");
    assert_eq!(without.wing, None);
}
