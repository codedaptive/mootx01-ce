// codechi:test rit
// The access pin's held-output check: each kind of inference output counts as
// held on its own.

use super::Progress;

/// Each kind of inference output counts as held on its own, so the access
/// pin stays in force for it: a cursor past byte zero, staged facts, typed
/// candidates, coverage and partial ranges kept across a typed partial-pass
/// retry, and untyped candidates. Every term is checked from an empty
/// checkpoint, and every failing term is reported.
#[test]
fn each_kind_of_inference_output_is_held_output() {
    use fact_extraction_kit::*;
    let empty: Progress = serde_json::from_value(serde_json::json!({"version":1,"sourceId":"s","sourceDigest":"d",
        "recipeId":"r","contentKind":0,"outcome":"pending","nextStart":0,"nextStartUTF8Byte":0,"maximumCharacters":1,
        "readyToPublish":false,"candidates":[],"rejectedCandidates":0,"attempts":0,"malformedAttempts":0,
        "nextAttemptAt":0.0,"leaseUntil":0.0,"leaseToken":"","reason":""})).unwrap();
    assert!(!empty.holds_inference_output());
    let raw=FactCandidate { source_attribution_proof: None, subject:"Ada".into(), predicate:"birthday_on".into(), object:"June 20".into(),
        evidence_quote:"Ada's birthday is June 20".into(), confidence:0.99, assertion_kind:FactAssertionKind::Asserted, search_aliases:vec![] };
    let value=CanonicalFactNormalizer::normalize(CanonicalFactInput {candidate:&raw,polarity:CanonicalFactPolarity::Positive,
        modality:CanonicalFactModality::Factual,attribution:None}).unwrap();
    let grounded=GroundedFactCandidate { source_attribution_proof: None, subject:raw.subject.clone(), predicate:raw.predicate.clone(),
        object:raw.object.clone(), evidence_quote:raw.evidence_quote.clone(), evidence_span:FactSourceSpan {start:0,end:25,start_utf8_byte:0,end_utf8_byte:25},
        confidence:raw.confidence, assertion_kind:raw.assertion_kind, search_aliases:vec![], search_projection:String::new() };
    let typed=|progress: crate::derivations::TypedFactProgress| { let mut held=empty.clone(); held.typed=Some(progress); held };
    let mut cursor=empty.clone(); cursor.next_start=1;
    let mut staged=empty.clone(); staged.ready_to_publish=true;
    let mut untyped=empty.clone(); untyped.candidates=vec![grounded.clone()];
    let cases=[
        ("a cursor past byte zero",cursor),
        ("staged facts",staged),
        ("typed coverage",typed(crate::derivations::TypedFactProgress {
            covered_ranges: vec![crate::derivations::SourceByteRange::new(0,1)], ..Default::default() })),
        ("typed partial ranges",typed(crate::derivations::TypedFactProgress {
            partial_ranges_by_shape: std::collections::BTreeMap::from([("shape".into(),vec![crate::derivations::SourceByteRange::new(0,1)])]),
            ..Default::default() })),
        ("typed candidates",typed(crate::derivations::TypedFactProgress {
            candidates: vec![crate::derivations::TypedFactCandidate {candidate:grounded,canonical_value:value,judge_source:Default::default()}], ..Default::default() })),
        ("untyped candidates",untyped),
    ];
    let missed:Vec<&str>=cases.iter().filter(|(_,progress)|!progress.holds_inference_output()).map(|(term,_)|*term).collect();
    assert!(missed.is_empty(),"not counted as held output: {missed:?}");
}
