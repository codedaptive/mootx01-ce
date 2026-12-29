use locus_kit::provenance::Sensitivity;

/// The v2 row of a drawer, redacted by LocusKit's fail-closed decode of its
/// provenance: Normal and Elevated keep the composed row; Restricted and
/// Secret carry their marker as subject and no body field. An undeclared raw
/// decodes to Secret and gets exactly the secret treatment.
pub fn v2_candidate_from_drawer(drawer: &locus_kit::drawer::Drawer) -> crate::result_composer::CandidateRowData {
    let mut row = crate::result_composer::candidate_from_drawer(drawer);
    match Sensitivity::from_provenance_fail_closed(drawer.provenance) {
        Sensitivity::Normal | Sensitivity::Elevated => row,
        Sensitivity::Restricted => {
            row.subject = Some(crate::result_composer::RESTRICTED_MARKER.to_owned());
            clear_v2_body_fields(&mut row);
            row
        }
        Sensitivity::Secret => {
            row.subject = Some(crate::result_composer::SECRET_MARKER.to_owned());
            clear_v2_body_fields(&mut row);
            row
        }
    }
}

fn clear_v2_body_fields(row: &mut crate::result_composer::CandidateRowData) {
    row.best_span = None;
    row.ssc_facts = None;
    row.distilled = None;
    row.representation = None;
    row.content = None;
    row.extents = None;
    row.exemplars = None;
}
