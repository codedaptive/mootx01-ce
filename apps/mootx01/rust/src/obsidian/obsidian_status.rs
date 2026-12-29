//! `ObsidianStatus`: the Obsidian sync-status discriminated union.

/// All fields use owned Strings for checkpoint/reason timestamps to avoid
/// chrono dependency (matching review/drawer_input.rs: ISO8601 strings are stored as-is;
/// string comparison is valid for UTC ISO8601).
///
/// pendingCount/totalCount/recordCount use i64, the contract's integer type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObsidianStatus {
    /// Service started; startup resync in progress — no checkpoint yet.
    Starting,
    /// Active filesystem scan in progress — discovered changes being enumerated.
    Scanning,
    /// Actively writing changes to the vault.
    ///
    /// pendingCount and totalCount appear together (both or neither).
    /// pendingCount <= totalCount enforced by the invariant.
    /// checkpoint fields track last committed sync point (may be from a prior run).
    Synchronizing {
        pending_count: Option<i64>,
        total_count: Option<i64>,
        checkpoint_at: Option<String>,
        record_count: Option<i64>,
    },
    /// Sync complete; next poll scheduled. checkpoint fields reflect last commit.
    Idle {
        checkpoint_at: Option<String>,
        record_count: Option<i64>,
    },
    /// Idle; waiting until the next scheduled poll tick.
    ///
    /// `until` is the ISO8601 timestamp of the next wake, if known.
    Waiting {
        until: Option<String>,
        checkpoint_at: Option<String>,
        record_count: Option<i64>,
    },
    /// Service is disabled (user-disabled or vault not selected).
    ///
    /// checkpoint fields PRESERVED from the last successful sync so that
    /// re-enable can resume without a full rescan.
    Paused {
        checkpoint_at: Option<String>,
        record_count: Option<i64>,
    },
    /// Sync was running and was interrupted by a transient condition.
    ///
    /// retryable == true  → caller may call retry to resume.
    /// retryable == false → requires manual intervention (terminal).
    ///
    /// pendingCount/totalCount may be present when the interruption happened
    /// mid-batch (carrying over the in-progress progress counters).
    Interrupted {
        reason: String,
        retryable: bool,
        pending_count: Option<i64>,
        total_count: Option<i64>,
        checkpoint_at: Option<String>,
        record_count: Option<i64>,
    },
    /// Service cannot start because a precondition is permanently unmet.
    ///
    /// No retryable field — blocked states are not auto-retried.
    Blocked {
        reason: String,
        checkpoint_at: Option<String>,
        record_count: Option<i64>,
    },
    /// Sync failed with a non-recoverable error after an attempt.
    ///
    /// retryable == true  → daemon will retry automatically.
    /// retryable == false → requires external intervention (e.g. manual repair).
    Failed {
        reason: String,
        retryable: bool,
        checkpoint_at: Option<String>,
        record_count: Option<i64>,
    },
}
