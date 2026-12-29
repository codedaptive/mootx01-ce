//! The transfer family's tool prefix, sidecar name, scope and format names,
//! and reason codes, as CommunityTransferCoordinator.swift and
//! CommunityContractDispatch.swift spell them.

/// The name prefix of the nine transfer tools. Its own constant, because
/// `contract`'s `TOOL_PREFIX` is built only with `amk-community-hook`.
pub const TRANSFER_TOOL_PREFIX: &str = "moot_community_transfer_";

/// The job sidecar in the layout directory.
pub const TRANSFER_JOBS_FILE: &str = "transfer-jobs.json";

/// The one export scope token the daemon resolves.
pub const ELIGIBLE_ALL: &str = "eligible-all";

/// The description of the `eligible-all` scope.
pub const ELIGIBLE_ALL_DESCRIPTION: &str = "All currently export-eligible records";

/// The format name of a MOOT JSON seed file.
pub const MOOT_JSON_FORMAT: &str = "MOOT JSON";

/// The format name of any other file.
pub const UNKNOWN_FORMAT: &str = "Unknown";

/// An export file name that is not one plain path component.
pub const INPUT_MALFORMED: &str = "input-malformed";

/// An export file name that resolves outside the granted directory.
pub const DESTINATION_FORBIDDEN: &str = "destination-forbidden";

/// An entry already exists at the export target; it is left as it is.
pub const DESTINATION_EXISTS: &str = "destination-exists";

/// The bookmark names no usable location.
pub const PERMISSION_REVOKED: &str = "permission-revoked";

/// The plan is unknown, or the estate changed since it was made.
pub const PLAN_STALE: &str = "plan-stale";

/// Policy forbids the plan or the scope.
pub const POLICY_REFUSED: &str = "policy-refused";

/// An error the contract has no other code for.
pub const UNEXPECTED_FAILURE: &str = "unexpected-failure";

/// The waiting reason of a job that was running when the daemon stopped.
pub const JOB_INTERRUPTED: &str = "job-interrupted";

/// No transfer coordinator is wired into the dispatch.
pub const DAEMON_BLOCKED: &str = "daemon-blocked";

#[cfg(test)] #[path = "transfer_constants_tests.rs"] mod tests;
