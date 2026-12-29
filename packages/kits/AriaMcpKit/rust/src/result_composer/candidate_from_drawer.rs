//! `candidate_from_drawer`: the redaction-aware S2 row data of a hydrated drawer.

use super::{iso8601_flex, truncate_first_sentence, CandidateRowData, NO_SUBJECT_MARKER, RESTRICTED_MARKER, SECRET_MARKER};

/// Build a `CandidateRowData` from a hydrated `Drawer`, ready for S2 rendering.
///
/// Redaction wins over subject: the tier is LocusKit's fail-closed decode of
/// the drawer's provenance, which reads an undeclared raw as secret.
/// Restricted and secret replace the subject field with the matching marker,
/// so a caller that hydrates a row outside the gated
/// `structured_drawers_by_id` path still gets a safe row.
///
/// `best_span` is the normalized first sentence of `drawer.content`, capped at
/// 120 grapheme clusters. Admissible rows copy `drawer.ssc_facts`; restricted or
/// secret rows withhold it, and absent facts render as `-`.
/// The score field is None (S2 is unranked).
pub fn candidate_from_drawer(drawer: &locus_kit::drawer::Drawer) -> CandidateRowData {
    use locus_kit::provenance::Sensitivity;
    let sens = Sensitivity::from_provenance_fail_closed(drawer.provenance);
    let subject = match sens {
        Sensitivity::Restricted => Some(RESTRICTED_MARKER.to_string()),
        Sensitivity::Secret    => Some(SECRET_MARKER.to_string()),
        _ => drawer.subject.clone().or_else(|| Some(NO_SUBJECT_MARKER.to_string())),
    };
    // Redaction boundary: best_span is body-derived content.
    // Restricted/secret drawers MUST NOT leak body text through the best_span
    // column — the same access control that gates the subject field applies here.
    // Non-redacted drawers use the normalized first sentence, capped at 120 grapheme clusters.
    let best_span: Option<String> = match sens {
        Sensitivity::Restricted | Sensitivity::Secret => None, // never leak body
        _ => {
            let body = drawer.content.trim();
            if body.is_empty() {
                None
            } else {
                let row_text = truncate_first_sentence(body);
                if row_text.is_empty() { None } else { Some(row_text) }
            }
        }
    };
    let ssc_facts = match sens {
        Sensitivity::Restricted | Sensitivity::Secret => None,
        _ => drawer.ssc_facts.clone(),
    };
    let event_time = iso8601_flex(drawer.event_time);
    CandidateRowData::new(
        drawer.id.clone(),
        subject,
        best_span,
        ssc_facts,
        event_time,
        None,           // S2 is unranked — no score
    )
}
