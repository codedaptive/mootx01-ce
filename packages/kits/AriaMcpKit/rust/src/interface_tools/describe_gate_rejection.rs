//! `describe_gate_rejection`: the actionable message for an illegal-state-transition gate rejection.
use super::ever_accepted_messages::EVER_ACCEPTED_OWNER_PATH;

/// Map an illegal-state-transition gate rejection to an actionable English
/// message, or return `None` if the reason does not encode a gate rejection.
///
/// Parses the state and verb names out of the message text produced by
/// `GateViolation::Display` → `RowStateError::Display`. The canonical pattern
/// is "illegal state transition: <state> --<verb>-->".  The function is
/// conservative: if parsing fails for any reason it returns `None` so the
/// caller falls through to the generic "{verb} failed: {reason}" form. No
/// panic, no unwrap.
///
/// **Message table**:
/// ```text
/// active  + reject          → "cannot reject an active memory; contest or withdraw it first"
/// active  + promote/accept  → "only pending memories can be accepted; this memory is already active"
/// accepted + reject         → "accepted memories are audit-grade and cannot be rejected
///                               or erased by an agent; supersede or withdraw it instead;
///                               only the estate owner can remove it; ask the owner
///                               rather than act for them"
/// rejected + reject         → "memory is already rejected"
/// rejected + *              → "rejected memories cannot be mutated this way; re-file the content
///                               to start a new memory"
/// pending  + supersede      → "cannot supersede a pending memory; confirm or reject it first"
/// tombstoned + *            → "memory has been permanently erased and cannot be mutated"
/// *        + *              → "the memory's current state (<state>) does not allow this mutation;
///                               check it with moot_memory_search"
/// ```
/// Each message is prefixed with the caller-supplied verb, e.g. "update failed: …".
pub(crate) fn describe_gate_rejection(verb: &str, reason: &str) -> Option<String> {
    // The sentinel substring produced by GateViolation::Display on a BasisViolation
    // wrapping a RowStateError::IllegalTransition.
    const SENTINEL: &str = "illegal state transition: ";
    let start = reason.find(SENTINEL)?;
    let tail = &reason[start + SENTINEL.len()..];
    // Parse "<state> --<verb>-->" out of tail.
    let dash_pos = tail.find(" --")?;
    let from_str = tail[..dash_pos].trim();
    let after_dash = &tail[dash_pos + 3..];
    let end_pos = after_dash.find("-->")?;
    let gate_verb = after_dash[..end_pos].trim();

    // Map (from_state_name, gate_verb_name) to a clean actionable message.
    // The English state/verb names come from Display impls on RowState / RowVerb.
    let body = match (from_str, gate_verb) {
        ("active", "reject") =>
            "cannot reject an active memory; contest or withdraw it first".to_string(),
        ("active", "promote") | ("active", "accept") =>
            "only pending memories can be accepted; this memory is already active".to_string(),
        // Accepted --Contest--> is legal (cookbook §9.3), so
        // only a reject from accepted takes this arm; accepted's other
        // refusals (tombstone, observe, mutate, expire) take the default.
        // The text offers no contest: leaving accepted never
        // opens the erase, and only the owner path removes the memory.
        ("accepted", "reject") => format!(
            "accepted memories are audit-grade and cannot be rejected or erased by an agent; \
             supersede or withdraw it instead; {EVER_ACCEPTED_OWNER_PATH}"),
        ("rejected", "reject") =>
            "memory is already rejected".to_string(),
        ("rejected", _) =>
            "rejected memories cannot be mutated this way; re-file the content to start \
             a new memory".to_string(),
        ("pending", "supersede") =>
            "cannot supersede a pending memory; confirm or reject it first".to_string(),
        ("tombstoned", _) =>
            "memory has been permanently erased and cannot be mutated".to_string(),
        _ =>
            format!(
                "the memory's current state ({from_str}) does not allow this mutation; \
                 check it with moot_memory_search"
            ),
    };
    Some(format!("{verb} failed: {body}"))
}
