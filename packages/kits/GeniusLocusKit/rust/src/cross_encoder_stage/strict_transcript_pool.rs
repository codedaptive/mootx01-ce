// strict_transcript_pool: the hits eligible for the strict transcript recipe, in order.

use crate::recall::RecallHit;
use locus_kit::provenance::Sensitivity;

use super::{classify_transcript, TranscriptEligibility};

/// Preserve the incoming order while retaining only records eligible for the
/// strict transcript recipe. The coordinator bounds the input to the stage
/// pool before calling this helper.
pub fn strict_transcript_pool(hits: &[RecallHit]) -> Vec<RecallHit> {
    hits.iter()
        .filter(|hit| hit.drawer.as_ref().is_some_and(|drawer| {
            // The current adjective ceiling does not admit capture-sensitive
            // text. Fail closed before a classifier receives any source body:
            // an unknown provenance encoding decodes to Secret and is refused.
            matches!(
                Sensitivity::from_provenance_fail_closed(drawer.provenance),
                Sensitivity::Normal | Sensitivity::Elevated
            )
                && classify_transcript(drawer) != TranscriptEligibility::NotTranscript
        }))
        .cloned()
        .collect()
}
