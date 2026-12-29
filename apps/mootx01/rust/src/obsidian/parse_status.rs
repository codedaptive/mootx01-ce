//! `parse_status`: an `ObsidianStatus` from a JSON entry, with
//! `parse_checkpoint` and `parse_pending_total`, the helpers only it uses.

use super::ObsidianStatus;

/// Parse an ObsidianStatus from a JSON object (e.g. a vector entry).
///
/// Returns `None` when the "state" field is missing or unrecognised —
/// unknown states fail closed per the contract.
///
/// The `_comment` field (used in vector files for human documentation) is
/// silently ignored. All other unexpected fields are also ignored so that
/// vectors can carry forward-compatible additions without breaking existing
/// tests.
pub fn parse_status(entry: &serde_json::Value) -> Option<ObsidianStatus> {
    let state = entry["state"].as_str()?;

    // Checkpoint fields — read together; both or neither.
    // parse_checkpoint enforces the invariant: if one is present the other
    // must be present too; mismatched pairs return (None, None) with a debug
    // warning rather than silently violating the invariant.
    let (checkpoint_at, record_count) = parse_checkpoint(entry);

    match state {
        "starting" => Some(ObsidianStatus::Starting),

        "scanning" => Some(ObsidianStatus::Scanning),

        "synchronizing" => {
            // pendingCount and totalCount appear together.
            let (pending_count, total_count) = parse_pending_total(entry);
            Some(ObsidianStatus::Synchronizing {
                pending_count,
                total_count,
                checkpoint_at,
                record_count,
            })
        }

        "idle" => Some(ObsidianStatus::Idle { checkpoint_at, record_count }),

        "waiting" => {
            let until = entry.get("until")
                .and_then(|v| v.as_str())
                .map(String::from);
            Some(ObsidianStatus::Waiting { until, checkpoint_at, record_count })
        }

        "paused" => Some(ObsidianStatus::Paused { checkpoint_at, record_count }),

        "interrupted" => {
            let reason = entry["reason"].as_str()?.to_string();
            let retryable = entry["retryable"].as_bool()?;
            // pendingCount/totalCount may be present when interrupted mid-batch.
            let (pending_count, total_count) = parse_pending_total(entry);
            Some(ObsidianStatus::Interrupted {
                reason,
                retryable,
                pending_count,
                total_count,
                checkpoint_at,
                record_count,
            })
        }

        "blocked" => {
            let reason = entry["reason"].as_str()?.to_string();
            Some(ObsidianStatus::Blocked {
                reason,
                checkpoint_at,
                record_count,
            })
        }

        "failed" => {
            let reason = entry["reason"].as_str()?.to_string();
            let retryable = entry["retryable"].as_bool()?;
            Some(ObsidianStatus::Failed {
                reason,
                retryable,
                checkpoint_at,
                record_count,
            })
        }

        // Unknown states fail closed — unknown field/enum → None.
        _ => None,
    }
}

/// Parse checkpoint fields; enforce the both-or-neither invariant.
///
/// Returns (None, None) when either field is absent or the pair is mismatched.
fn parse_checkpoint(entry: &serde_json::Value) -> (Option<String>, Option<i64>) {
    let ca = entry.get("checkpointAt").and_then(|v| v.as_str()).map(String::from);
    let rc = entry.get("recordCount").and_then(|v| v.as_i64());
    // Invariant: both or neither.
    match (ca, rc) {
        (Some(c), Some(r)) => (Some(c), Some(r)),
        (None, None) => (None, None),
        // Mismatched — treat as both absent (fail safely).
        _ => (None, None),
    }
}

/// Parse pendingCount/totalCount; enforce the both-or-neither and ≤ invariant.
///
/// Returns (None, None) when mismatched or when pendingCount > totalCount.
fn parse_pending_total(entry: &serde_json::Value) -> (Option<i64>, Option<i64>) {
    let p = entry.get("pendingCount").and_then(|v| v.as_i64());
    let t = entry.get("totalCount").and_then(|v| v.as_i64());
    match (p, t) {
        (Some(p_val), Some(t_val)) if p_val <= t_val => (Some(p_val), Some(t_val)),
        (None, None) => (None, None),
        // Mismatched or invariant violation — omit both.
        _ => (None, None),
    }
}

#[cfg(test)]
#[path = "parse_status_tests.rs"]
mod tests;
