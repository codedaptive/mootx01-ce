//! `insert_cleared_representation`.
use super::*;

/// Merge the content-derived NULLs into a content-writing UPDATE's value map: every
/// write that touches `content` NULLs ssc_facts and the subject trio in the same
/// statement, so derived text can never outlive the content it was derived from (the
/// regeneration trigger and the erasure scrub). Existing caller values win on key
/// collision by construction — no caller writes representation columns and content
/// in one statement.
pub(crate) fn insert_cleared_representation(values: &mut BTreeMap<String, TypedValue>) {
    for column in [
        "ssc_facts",
        "subject",
        "subject_pipeline_version",
        "subject_at",
    ] {
        values
            .entry(column.to_string())
            .or_insert(TypedValue::Null);
    }
}
