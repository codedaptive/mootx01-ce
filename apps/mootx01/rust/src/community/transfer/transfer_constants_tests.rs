// codechi:test zut
use super::*;

/// The literals CommunityTransferCoordinator.swift and
/// CommunityContractDispatch.swift spell.
#[test]
fn constants_match_swift_literals() {
    assert_eq!(TRANSFER_TOOL_PREFIX, "moot_community_transfer_");
    assert_eq!(TRANSFER_JOBS_FILE, "transfer-jobs.json");
    assert_eq!(ELIGIBLE_ALL, "eligible-all");
    assert_eq!(ELIGIBLE_ALL_DESCRIPTION, "All currently export-eligible records");
    assert_eq!((MOOT_JSON_FORMAT, UNKNOWN_FORMAT), ("MOOT JSON", "Unknown"));
    assert_eq!(
        [PERMISSION_REVOKED, PLAN_STALE, POLICY_REFUSED, UNEXPECTED_FAILURE, JOB_INTERRUPTED, DAEMON_BLOCKED],
        ["permission-revoked", "plan-stale", "policy-refused", "unexpected-failure", "job-interrupted", "daemon-blocked"]
    );
    assert_eq!(
        [INPUT_MALFORMED, DESTINATION_FORBIDDEN, DESTINATION_EXISTS],
        ["input-malformed", "destination-forbidden", "destination-exists"]
    );
}
