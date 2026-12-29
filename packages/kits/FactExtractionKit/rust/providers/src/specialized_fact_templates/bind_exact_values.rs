use fact_extraction_kit::ShapedFactRequest;
use std::collections::BTreeSet;

/// Derive evidence from copied values, without a relation-language dictionary.
/// Complete source sentences/lines are retained, never token prefixes; every
/// eligible binding must resolve to the same exact span.
pub(crate) fn bind_exact_values(request:&ShapedFactRequest,subject:&str,value:&str)->Result<(String,String),String> {
    let source=&request.request.source_text;
    let [span]=request.request.eligible_source_spans.as_slice() else{return Err("ambiguous_attribution_chunk".into());};
    let mut labels=source.lines().filter_map(|line|line.split_once(':').map(|(label,_)|label.trim_end_matches([' ', '\u{00a0}']))).collect::<BTreeSet<_>>();
    labels.insert(subject);
    let mut candidates=BTreeSet::new();
    for line in source.lines() {
        let mut clauses=Vec::new();
        let mut start=0;
        for (offset,ch) in line.char_indices() {
            let end=offset+ch.len_utf8();
            if ['.','!','?','。','！','？'].contains(&ch)&&line[end..].chars().next().is_none_or(char::is_whitespace) {
                clauses.push(&line[start..end]);start=end;
            }
        }
        if start<line.len(){clauses.push(&line[start..]);}
        for clause in clauses {
            let quote=clause.trim();
            if quote.is_empty()||quote.match_indices(value).count()!=1||quote.chars().count()>fact_extraction_kit::FactGroundingValidator::MAXIMUM_EVIDENCE_CHARACTERS {continue;}
            // Repeated identical source quotes cannot be bound to one span. A
            // repeat that names the subject is a second mention of the claim
            // (also when it sits inside a longer sentence), so the binding is
            // ambiguous rather than resolved by the other occurrence.
            if source.match_indices(quote).count()!=1 {
                if quote.contains(subject) {return Err("ambiguous_or_missing_bound_values".into());}
                continue;
            }
            let proofs=labels.iter().filter_map(|speaker|fact_extraction_kit::SourceAttributionProof::create_in_chunk(source,quote,speaker,&request.request.source_digest,span)).collect::<Vec<_>>();
            if proofs.len()>1 {continue;}
            let attribution=proofs.first().map(|proof|proof.speaker.clone()).unwrap_or_default();
            if !quote.contains(subject)&&attribution!=subject {continue;}
            candidates.insert((quote.to_owned(),attribution));
        }
    }
    if candidates.len()!=1{return Err("ambiguous_or_missing_bound_values".into());}
    Ok(candidates.into_iter().next().unwrap())
}
