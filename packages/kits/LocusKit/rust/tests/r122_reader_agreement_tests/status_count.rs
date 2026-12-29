// codechi:test zut
//! LOCUSKIT_SPEC § B-8c: the status count counts only declared Normal and Elevated drawers.

use super::support::*;

// --- The status count of visible, bulk-exportable drawers -------------------

/// The counts an estate status reports for one stored drawer. A drawer in
/// state 0 with non-empty content and no tombstone counts in `active` and
/// `subject_eligible` only when its sensitivity raw is declared Normal (0) or
/// Elevated (16). Each mismatch names the raw written before that count.
#[test]
fn v5_status_count_counts_only_declared_normal_and_elevated_drawers() {
    // Count one stored drawer at every raw sensitivity. Reusing that row avoids
    // opening, provisioning and capturing into 64 separate on-disk estates.
    let f = fixture();
    let id = capture(&f, "r122 status count", NOW);
    let mut mismatches = Vec::new();
    for raw in RAW_RANGE {
        write_adjective_bitmap(&f, &id, raw << 6);
        assert_eq!(stored_adjective_bitmap(&f, &id), raw << 6, "fixture stores sensitivity raw {raw}");
        let counts = f.estate.count_status_drawers().expect("count status drawers");
        let expected = if raw == 0 || raw == 16 { 1 } else { 0 };
        if counts.active != expected || counts.subject_eligible != expected {
            mismatches.push(format!(
                "sensitivity raw {raw}: active {} and subject_eligible {}, ruling expects {expected} each",
                counts.active, counts.subject_eligible
            ));
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}
