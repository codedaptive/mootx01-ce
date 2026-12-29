//! `describe_verb_error`: the user-facing text of a `VerbError`, with
//! `strip_enum_prefix` removing internal type-name prefixes from its reasons.
use genius_locus_kit::VerbError;

use super::describe_gate_rejection::describe_gate_rejection;
use super::ever_accepted_messages::EVER_ACCEPTED_ERASE_MESSAGE;

/// Produce a user-facing string for a `VerbError`.
///
/// For `UnderlyingEstateFailure` whose reason encodes an illegal state
/// transition, emits an actionable message from the table.
/// `UnderlyingStorageFailure` gives the verb and the storage error's display
/// text unchanged.  Every other variant has its own textual description.
pub(super) fn describe_verb_error(ve: &VerbError) -> String {
    match ve {
        VerbError::UnderlyingEstateFailure { verb, reason } => {
            // Detect illegal-state-transition gate rejections embedded in the
            // InvalidContent message. The reason looks like:
            //   "InvalidContent: state mutation rejected by gate: illegal state transition: <state> --<verb>-->"
            // Parse out the "<state>" and "<verb>" to look up the clean message.
            if let Some(msg) = describe_gate_rejection(verb, reason) {
                return msg;
            }
            // LocusKit formats DrawerNotFound as "DrawerNotFound: id='{id}'";
            // reformat it to the "drawer not found: {id}" shape AI consumers see.
            if let Some(rest) = reason.strip_prefix("DrawerNotFound: id='") {
                let drawer_id = rest.trim_end_matches('\'');
                return format!("drawer not found: {drawer_id}");
            }
            // Strip internal Rust type-name prefixes (e.g. "InvalidContent: room
            // must not be empty") that the substrate error chain can prepend.
            // These are implementation-private names that must not appear in
            // AI-client-facing messages.
            let cleaned = strip_enum_prefix(reason);
            format!("{verb} failed: {cleaned}")
        }
        VerbError::UnderlyingStorageFailure { verb, reason, .. } => {
            format!("{verb} failed: {reason}")
        }
        VerbError::NotSupportedByEstate { verb } => {
            format!("verb '{verb}' is not callable on this estate: the estate refused the operation")
        }
        VerbError::RejectedByLexicon { verb, noun } => {
            format!("verb '{verb}' is not accepted on noun '{noun}' by the AriaLexicon acceptance matrix")
        }
        VerbError::EmptyReanchor { row_id } => {
            // row_id is String — use Display ({}) not Debug ({:?}) to omit the Debug quotes.
            format!("reanchor of row {row_id} requires at least one of toRoom or toUDC")
        }
        VerbError::ExpungeNotConfirmed { row_id } => {
            // The caller-facing field is "confirmed": name it exactly so an AI
            // caller can retry with the right argument rather than dead-end on a
            // mismatch between this message and the tool schema.
            format!("expunge of {row_id} requires confirmed=true.")
        }
        VerbError::CrossKitVectorDeleteFailed { row_id, reason } => {
            format!(
                "expunge of row {row_id} is incomplete: the LocusKit content was removed but \
                 the vector embedding survived ({reason}). Retry the expunge — do not report \
                 this row as deleted."
            )
        }
        // S-3: the same agent-facing text the v2 erase
        // returns; it names who must act, never how.
        VerbError::EverAcceptedRefused { .. } => EVER_ACCEPTED_ERASE_MESSAGE.to_string(),
        // A LocusKit discipline violation other than S-3's. The states are
        // LocusKit's raw belief states; the reason is display text.
        VerbError::DisciplineViolation { verb, from, to, reason } => {
            format!("{verb} failed: discipline violation ({from}\u{2192}{to}): {reason}")
        }
    }
}

/// Strip a leading `EnumCaseName: ` prefix from a substrate error reason
/// string, when present. The substrate error chain can prepend type/variant
/// names like `"InvalidContent: "` that are internal implementation details
/// and must not appear in AI-client-facing messages.
///
/// Strips at most one prefix. The pattern is a run of alphanumeric or
/// underscore characters (no spaces) followed by `": "`. A plain English
/// sentence fragment like "state mutation rejected" does NOT match.
fn strip_enum_prefix(reason: &str) -> &str {
    if let Some(sep) = reason.find(": ") {
        let prefix = &reason[..sep];
        let is_enum_like = !prefix.is_empty()
            && prefix.chars().all(|c| c.is_alphanumeric() || c == '_');
        if is_enum_like {
            return &reason[sep + 2..];
        }
    }
    reason
}
