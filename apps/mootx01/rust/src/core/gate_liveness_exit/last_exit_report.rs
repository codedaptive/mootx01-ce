//! core/gate_liveness_exit/last_exit_report.rs — the last-exit report line of a
//! gate liveness exit.

/// The last-exit report: one line of JSON with sorted keys and no newline, the
/// shape of the daemon's other resident outcomes. The bytes match Swift
/// `ResidentLivenessExit.lastExitReport` (JSONSerialization with sorted keys)
/// for its inputs: neither the reason nor the digest holds a '/', the one
/// character JSONSerialization escapes and serde_json does not.
pub fn last_exit_report(reason: &str, module_digest: &str) -> String {
    format!(
        r#"{{"mode":"resident","moduleDigest":{},"outcome":"gate-liveness-exit","reason":{}}}"#,
        json_string(module_digest),
        json_string(reason),
    )
}

/// `text` as a JSON string literal, quoted and escaped.
fn json_string(text: &str) -> String {
    serde_json::Value::from(text).to_string()
}

#[cfg(test)]
#[path = "last_exit_report_tests.rs"]
mod tests;
