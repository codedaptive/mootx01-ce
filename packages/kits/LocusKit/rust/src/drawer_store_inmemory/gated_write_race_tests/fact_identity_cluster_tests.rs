// codechi:test rit
//! Stored fact identity matching: Cluster A and withdrawn rows only.
use super::*;

/// A stored row is refreshable only as a declared Cluster-A machine fact: raws
/// 0-3 with a non-empty extraction schema. Every other raw, undeclared raws 4-15
/// included, and every row without an extraction schema, is left as it is.
#[test]
fn is_refreshable_fact_row_admits_only_declared_cluster_a() {
    for raw in 0..64_i64 {
        let machine = StorageRow::from_pairs([
            ("extractionSchemaVersion", TypedValue::Text("kgfact-extraction-v1".into())),
            ("adjectiveBitmap", TypedValue::Int(raw)),
        ]);
        assert_eq!(is_refreshable_fact_row(&machine), (0..=3).contains(&raw), "raw {raw}");
        let user_fact = StorageRow::from_pairs([
            ("extractionSchemaVersion", TypedValue::Text(String::new())),
            ("adjectiveBitmap", TypedValue::Int(raw)),
        ]);
        assert!(!is_refreshable_fact_row(&user_fact), "raw {raw}: no extraction schema, never refreshed");
    }
}

/// The identity match takes a stored machine fact only in Cluster A (raws 0-3)
/// or as withdrawn (raw 18). Raws 4-15, Superseded (16) and terminal (32) rows
/// are not matched, so their candidates keep their own ids.
#[test]
fn assign_stored_fact_identities_matches_cluster_a_and_withdrawn_only() {
    let raws = [0_i64, 1, 3, 4, 15, 16, 18, 32, 63];
    let mut facts = Vec::new();
    let mut rows = Vec::new();
    for raw in raws {
        let subject = format!("subject {raw}");
        rows.push(identity_row(raw, &subject));
        let mut candidate = KGFact::new(
            format!("new-{raw}"),
            subject,
            "p".to_string(),
            "o".to_string(),
            "src".to_string(),
            NOW,
        );
        candidate.evidence_quote = "q".to_string();
        candidate.source_digest = "d".to_string();
        facts.push(candidate);
    }
    let bound: std::collections::HashSet<String> =
        rows.iter().map(|row| string_value_of(row.get("id"))).collect();
    let inherited = assign_stored_fact_identities(&facts, &rows, &bound);
    for (raw, fact) in raws.iter().zip(inherited.iter()) {
        let expected = if [0_i64, 1, 3, 18].contains(raw) {
            format!("stored-{raw}")
        } else {
            format!("new-{raw}")
        };
        assert_eq!(fact.id, expected, "raw {raw}");
    }
}
