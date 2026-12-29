use std::collections::BTreeSet;

use genius_locus_kit::recall::{GLKRecallRequest, GLKRecallResult};
use locus_kit::filter::Filter;
use locus_kit::id_binding::texts_id_spellings;
use uuid::Uuid;

use super::record_read_under_grant::record_read_under_grant;
use crate::estate_registry::OpenEstate;
use crate::v2::core_memory::{V2MemoryFailure, V2MemoryOperationContext};
use crate::v2::read_under_grant_audit::{admit_with_rerun, ReadUnderGrantCandidate};

/// Under a live grant, a hit whose OWN adjective sensitivity is
/// restricted/secret is served only after its sensitivity_read_under_grant
/// row is written; an elevated-or-below row is admitted regardless of any
/// grant and is never audited. A hit whose write fails is left out as if the
/// ceiling had gated it, and the search reruns `recall` through
/// `recall_pass` without it. Runs on the anchor-excluded hit list, before the
/// packager; `result` ends as the last round's result with only admitted
/// hits, so it feeds the packager, rows and count. A rerun whose recall fails
/// ends the reruns and leaves `result` as the last audited result, served
/// gated; the recall's error is not passed on. Each failed audit's diagnostic
/// line, and the rerun-failed line, goes to stderr once, after admission.
pub(super) fn admit_search_hits(
    estate: &OpenEstate,
    context: &V2MemoryOperationContext,
    recall: &GLKRecallRequest,
    result: &mut GLKRecallResult,
    recall_pass: impl Fn(GLKRecallRequest) -> Result<GLKRecallResult, V2MemoryFailure>,
) {
    if context.sensitivity_ceiling.is_none() {
        return;
    }
    let admission = admit_with_rerun(
        result.hits.iter().filter_map(|hit| hit.drawer.as_ref()).map(ReadUnderGrantCandidate::from).collect(),
        Uuid::from_bytes(estate.handle.estate_uuid),
        context.grant_id,
        |candidate| record_read_under_grant(estate, context, candidate),
        |excluded| -> Result<Vec<ReadUnderGrantCandidate>, V2MemoryFailure> {
            let mut rerun = recall.clone();
            let excluded: Vec<&String> = excluded.iter().collect();
            rerun.frame.filter_chain.push(Filter::Not(Box::new(Filter::IdIn(texts_id_spellings(&excluded))))); // id-binding: stored-row key
            // A rerun can rank differently from the first pass if a lane
            // degrades between them: this path recalls with
            // `RecallFallbackPolicy::AllowDegraded`.
            *result = recall_pass(rerun)?;
            Ok(result.hits.iter().filter_map(|hit| hit.drawer.as_ref()).map(ReadUnderGrantCandidate::from).collect())
        },
    );
    for line in &admission.lines {
        eprintln!("{line}");
    }
    let admitted: BTreeSet<&str> = admission.admitted.iter().map(|candidate| candidate.id.as_str()).collect();
    result.hits.retain(|hit| hit.drawer.as_ref().is_some_and(|drawer| admitted.contains(drawer.id.as_str())));
}
