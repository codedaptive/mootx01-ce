use super::*;

// Locus owns saved-payload validation without depending on the extraction Kit.
// The optional proof's wire fields match FactExtractionKit's source proof v1.
pub(super) fn valid_saved_attribution(value:&KGFactCanonicalValue,fact:&KGFact,source:&str)->bool {
    // Without a proof: 1 is a plain value, 3 a template payload (ADR-037),
    // which carries no proof.
    let Some(json)=&value.source_attribution_proof else{
        return value.payload_version == if value.template_payload.is_some() {3} else {1};
    };
    #[derive(Deserialize)] #[serde(rename_all="camelCase")]
    struct Span{start:usize,end:usize,start_utf8_byte:usize,end_utf8_byte:usize}
    #[derive(Deserialize)] #[serde(rename_all="camelCase")]
    struct Proof{speaker:String,header_span:Span,evidence_span:Span,source_digest:String}
    let Ok(proof)=serde_json::from_value::<Proof>(json.clone())else{return false;};
    // A proof-carrying value is version 2 and never carries a template
    // payload: template values have no proof, so a value holding both is
    // refused at any version.
    if value.template_payload.is_some()||value.payload_version!=2||proof.source_digest!=recordsafe_digest(source)||value.attribution.as_ref().is_some_and(|a|a!=&proof.speaker)
        ||fact.evidence_quote.is_empty()||fact.evidence_quote.chars().count()>600{return false;}
    let span_text=|span:&Span|->Option<&str>{let text=source.get(span.start_utf8_byte..span.end_utf8_byte)?;
        (source[..span.start_utf8_byte].chars().count()==span.start&&source[..span.end_utf8_byte].chars().count()==span.end).then_some(text)};
    if span_text(&proof.evidence_span)!=Some(fact.evidence_quote.as_str())||span_text(&proof.header_span).is_none() {return false;}
    let occurrences:Vec<_>=source.match_indices(&fact.evidence_quote).collect();if occurrences.len()!=1||occurrences[0].0!=proof.evidence_span.start_utf8_byte{return false;}
    let mut headers=Vec::new();let mut offset=0;
    for line in source.split_inclusive('\n'){
        if let Some((raw_label,_))=line.split_once(':'){
            let label=raw_label.trim_end_matches([' ', '\u{00a0}']);
            if !label.is_empty()&&label==label.trim()&&label.len()<=80&&label.split_whitespace().count()<=4
                &&label.chars().all(|c|c.is_alphabetic()||c==' '||c=='-'||c=='_')
                &&!["date","context","attribution","time","fecha","datum","recommendations","suggestions","options","recommendation","recomendaciones","sugerencias","recommandations","empfehlungen","vorschläge"].contains(&label.to_lowercase().as_str()){headers.push((offset,offset+raw_label.len()+1,label));}
        }offset+=line.len();
    }
    let start=proof.evidence_span.start_utf8_byte;let end=proof.evidence_span.end_utf8_byte;
    let enclosed:Vec<_>=headers.iter().filter(|(at,_,_)|*at>start&&*at<end).collect();
    let governing=if enclosed.is_empty(){headers.iter().rev().find(|(at,_,_)|*at<=start).copied()}else{
        if enclosed.len()!=1 || (start>0 && source.as_bytes()[start-1]!=b'\n'){return false;}
        let header=*enclosed[0];
        if !saved_governing_date_prefix(&source[start..header.0]) || header.1>=end
            || source[header.1..end].trim().is_empty(){return false;}
        Some(header)
    };
    if governing!=Some((proof.header_span.start_utf8_byte,proof.header_span.end_utf8_byte,proof.speaker.as_str())){return false;}
    let evidence=saved_grounding_tokens(&fact.evidence_quote);
    // A blank (White_Space-only) subject or object is refused, as the Swift query copy and both receivers refuse it.
    !fact.object.trim().is_empty()&&saved_grounding_tokens(&fact.object).is_subset(&evidence)
        &&!fact.subject.trim().is_empty()
        &&(saved_grounding_tokens(&fact.subject).is_subset(&evidence)||fact.subject==proof.speaker)
}

fn saved_governing_date_prefix(prefix:&str)->bool {
    let Some(line)=prefix.strip_suffix('\n')else{return false;};
    let line=line.strip_suffix('\r').unwrap_or(line);
    let Some(date)=line.strip_prefix("Date: ")else{return false;};
    let b=date.as_bytes();
    b.len()==10 && b[4]==b'-' && b[7]==b'-'
        && b.iter().enumerate().all(|(i,c)|i==4||i==7||c.is_ascii_digit())
        && ("01"..="12").contains(&&date[5..7]) && ("01"..="31").contains(&&date[8..10])
}
