/// Expand only to the active, literal conversation header. The output remains
/// one unmodified source slice and is still checked by the common validator.
pub(crate) fn bind_speaker_evidence(source:&str,quote:&str,subject:&str,attribution:&str)->Result<String,String> {
    fn header(line:&str)->Option<&str> {
        let (raw_label,_)=line.split_once(':')?;
        let label=raw_label.trim_end_matches([' ', '\u{00a0}']);
        if label!=label.trim() || label.is_empty() || label.len()>80 {return None;}
        if ["date","context","attribution","time","fecha","datum","recommendations","suggestions","options","recommendation","recomendaciones","sugerencias","recommandations","empfehlungen","vorschläge"].contains(&label.to_lowercase().as_str()) {return None;}
        if !label.chars().all(|c|c.is_alphabetic()||c==' '||c=='-'||c=='_') || label.split_whitespace().count()>4 {return None;}
        Some(label)
    }
    let mut headers=Vec::new();let mut offset=0;
    for line in source.split_inclusive('\n') {if let Some(label)=header(line.trim_end_matches(['\r','\n'])) {headers.push((offset,label));} offset+=line.len();}
    let mut candidates=std::collections::BTreeSet::new();
    for (start,_) in source.match_indices(quote) {
        let end=start+quote.len();let active=headers.iter().rev().find(|(position,_)|*position<=start);
        let need_subject=!quote.contains(subject);
        let need_attribution=!attribution.is_empty()&&!quote.contains(attribution);
        let mut expanded_start=start;
        if !attribution.is_empty() {
            if let Some((_,label))=active {
                // A speaker label cannot be borrowed from a different turn.
                if *label!=attribution {continue;}
                if headers.iter().any(|(position,next)|*position>start&&*position<end&&*next!=attribution) {continue;}
            } else if need_attribution {continue;}
        }
        if need_subject||need_attribution {
            let Some((position,label))=active else {continue;};
            if (need_subject&&*label!=subject)||(need_attribution&&*label!=attribution) {continue;}
            if headers.iter().any(|(position,next)|*position>start&&*position<end&&*next!=*label) {continue;}
            expanded_start=*position;
        }
        let expanded=&source[expanded_start..end];
        if expanded.chars().count()>fact_extraction_kit::FactGroundingValidator::MAXIMUM_EVIDENCE_CHARACTERS {continue;}
        candidates.insert(expanded.to_owned());
    }
    if candidates.len()!=1 {return Err("unresolved_source_speaker_or_evidence_bound".into());}
    Ok(candidates.into_iter().next().unwrap())
}
