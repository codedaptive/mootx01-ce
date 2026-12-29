// brain/duty_census/duties_touched_by.rs — the duties an audit verb can change.

use std::collections::HashSet;

use crate::brain::duty_queue::DutyKind;

/// The duties an audit verb can change. Flag-only verbs name their duty;
/// every other verb is structural and names them all.
pub fn duties_touched_by(verb: &str) -> HashSet<DutyKind> {
    match verb {
        "setSubject" | "subjectRefused" => [DutyKind::SubjectBackfill].into_iter().collect(),
        locus_kit::drawer_store::ENCODE_COMPLETE_VERB | "reindexComplete" => HashSet::new(),
        _ => DutyKind::ALL.iter().copied().collect(),
    }
}
