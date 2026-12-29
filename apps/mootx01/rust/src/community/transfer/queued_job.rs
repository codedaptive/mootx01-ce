//! `queued_job`: a new job record, before its kind's own fields are set.

use persistence_kit::timestamp::format_iso8601_whole_seconds;

use super::persisted_job::PersistedJob;

/// A queued `kind` job for `plan_token`, created at `now_ms` (ISO 8601 UTC to
/// the second, as Swift's `ISO8601DateFormatter` writes it), with every
/// optional field absent.
pub(super) fn queued_job(kind: &str, plan_token: &str, now_ms: i64) -> PersistedJob {
    PersistedJob {
        kind: kind.to_owned(),
        plan_token: plan_token.to_owned(),
        state_kind: "queued".to_owned(),
        created: format_iso8601_whole_seconds(now_ms),
        source_url: None,
        dest_url: None,
        dest_file_name: None,
        scope_token: None,
        processed: None,
        total: None,
        counts_transferred: None,
        counts_skipped: None,
        counts_conflicted: None,
        counts_excluded: None,
        counts_failed: None,
        receipt: None,
        failed_reason: None,
        cancel_stage: None,
        cancel_transferred: None,
        cancel_skipped: None,
        cancel_conflicted: None,
        cancel_excluded: None,
        cancel_failed: None,
        waiting_reason: None,
    }
}

#[cfg(test)] #[path = "queued_job_tests.rs"] mod tests;
