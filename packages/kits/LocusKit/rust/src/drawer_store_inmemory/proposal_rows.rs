//! Proposal row encoding and decoding.
use super::*;

pub(super) fn proposal_values(p: &Proposal) -> BTreeMap<String, TypedValue> {
    let mut m = BTreeMap::new();
    m.insert("id".to_string(), TypedValue::Text(p.id.clone()));
    m.insert(
        "targetRowID".to_string(),
        TypedValue::Text(p.target_row_id.clone()),
    );
    m.insert(
        "justification".to_string(),
        p.justification
            .clone()
            .map(TypedValue::Text)
            .unwrap_or(TypedValue::Null),
    );
    m.insert(
        "candidateState".to_string(),
        TypedValue::Bitmap(p.candidate_state),
    );
    m.insert(
        "adjectiveBitmap".to_string(),
        TypedValue::Bitmap(p.adjective_bitmap),
    );
    m.insert(
        "operationalBitmap".to_string(),
        TypedValue::Bitmap(p.operational_bitmap),
    );
    m.insert(
        "provenanceBitmap".to_string(),
        TypedValue::Bitmap(p.provenance_bitmap),
    );
    m.insert(
        "udcCode".to_string(),
        TypedValue::Text(p.lattice_anchor.udc_code.clone()),
    );
    m.insert(
        "udcFacets".to_string(),
        p.lattice_anchor
            .udc_facets
            .clone()
            .map(TypedValue::Text)
            .unwrap_or(TypedValue::Null),
    );
    m.insert(
        "wikidataQID".to_string(),
        p.lattice_anchor
            .wikidata_qid
            .clone()
            .map(TypedValue::Text)
            .unwrap_or(TypedValue::Null),
    );
    m.insert(
        "wikidataQidsSecondary".to_string(),
        p.lattice_anchor
            .wikidata_qids_secondary
            .clone()
            .map(TypedValue::Text)
            .unwrap_or(TypedValue::Null),
    );
    m.insert("filedAt".to_string(), TypedValue::Timestamp(p.filed_at));
    m
}

pub(super) fn proposal_from_row(row: &StorageRow) -> Proposal {
    Proposal {
        id: string_value_of(row.get("id")),
        target_row_id: string_value_of(row.get("targetRowID")),
        justification: opt_string_value_of(row.get("justification")),
        candidate_state: i64_value_of(row.get("candidateState")),
        lattice_anchor: LatticeAnchor::new(
            string_value_of(row.get("udcCode")),
            opt_string_value_of(row.get("udcFacets")),
            opt_string_value_of(row.get("wikidataQID")),
            opt_string_value_of(row.get("wikidataQidsSecondary")),
        ),
        adjective_bitmap: i64_value_of(row.get("adjectiveBitmap")),
        operational_bitmap: i64_value_of(row.get("operationalBitmap")),
        provenance_bitmap: i64_value_of(row.get("provenanceBitmap")),
        filed_at: i64_value_of(row.get("filedAt")),
    }
}
