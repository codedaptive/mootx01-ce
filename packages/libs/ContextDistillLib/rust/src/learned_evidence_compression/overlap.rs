//! Span overlap test shared by recall protection and `compress`.

use super::evidence_span::EvidenceSpan;

pub(super) fn overlap(a:&EvidenceSpan,b:&EvidenceSpan)->bool {
    a.start_scalar<b.end_scalar && b.start_scalar<a.end_scalar
}
