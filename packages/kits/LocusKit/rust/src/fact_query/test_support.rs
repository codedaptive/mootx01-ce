use super::*;
pub(super) fn fixture(label:&str)->(String,KGFact,KGFactCanonicalValue) {
    let prefix="Préface 日本語\n";
    let quote="Je travaille maintenant chez Acme comme comptable.";
    let source=format!("{prefix}{label}: {quote}");
    let start=prefix.len();let end=start+label.len()+1;let evidence_start=end+1;
    let span=|a:usize,b:usize|serde_json::json!({"start":source[..a].chars().count(),"end":source[..b].chars().count(),"startUtf8Byte":a,"endUtf8Byte":b});
    let speaker=label.trim_end_matches([' ','\u{00a0}']);
    let proof=serde_json::json!({"speaker":speaker,"headerSpan":span(start,end),"evidenceSpan":span(evidence_start,source.len()),"sourceDigest":recordsafe_digest(&source)});
    let mut fact=KGFact::new("fact".into(),speaker.into(),"works_at".into(),"Acme".into(),"source".into(),0);
    fact.evidence_quote=quote.into();
    let value=KGFactCanonicalValue{template_payload:None,source_attribution_proof:Some(proof),catalog_id:"catalog".into(),catalog_digest:"digest".into(),
        shape_id:"work".into(),predicate_id:"works_at".into(),value_type:"text".into(),normalized_value:"Acme".into(),
        temporal_precision:None,assertion_kind:crate::kg_fact_operational::KGAssertionKind::Asserted,polarity:"positive".into(),modality:"factual".into(),attribution:Some(speaker.into()),payload_version:2};
    (source,fact,value)
}
