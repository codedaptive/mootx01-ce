use fact_extraction_kit::{
    CanonicalFactInput, CanonicalFactModality, CanonicalFactNormalizer, CanonicalFactPolarity, FactAssertionKind,
    FactCandidate, FactGroundingValidator, ShapedFactRequest,
};
use std::collections::BTreeSet;

use super::native_phrases::native_phrases;
use super::native_relations::{native_additional_relation, native_birthday_claim_count};
use super::native_source_lines::native_source_lines;
use super::native_text::{native_alias_name, native_assertion_match, native_name, native_safe_body, native_statements, native_words, scope_marker};

struct NativeBinding { alias: String, value: String, line: usize, speaker: Option<String> }

pub(crate) fn literal_fact(subject:&str,predicate:&str,value:&str,request:&ShapedFactRequest)
    -> Result<(FactCandidate,fact_extraction_kit::CanonicalFactValue),String> {
    // Some compact extractors copy a first-person clause into the person
    // slot, or leave it empty. Resolve only explicit conversation roles using
    // the same relation/evidence validator; never infer a person's name.
    let lines=native_source_lines(&request.request.source_text);
    let copied_first_person=(subject.starts_with("I ") || subject.starts_with("My "))
        && lines.iter().any(|line|!line.scoped && native_statements(line.body).iter().any(|clause|clause==subject));
    let unresolved_birthday_subject=predicate=="birthday_on" && subject.chars().next().is_some_and(char::is_lowercase)
        && ["you","your","brother","sister","mother","father","friend"].contains(&subject.to_lowercase().as_str())
        && native_birthday_claim_count(&lines,value)==1;
    if subject.is_empty() || copied_first_person || unresolved_birthday_subject
        || (subject==value && !native_name(subject) && !["user","assistant"].contains(&subject)) {
        let roles=lines.iter().filter(|line|!line.scoped).filter_map(|line|line.speaker)
            .filter(|role|["user","assistant"].contains(role)).collect::<BTreeSet<_>>();
        let mut accepted=Vec::new();
        for role in roles {
            if let Ok(pair)=literal_fact(role,predicate,value,request) {accepted.push(pair);}
        }
        return if accepted.len()==1 {Ok(accepted.remove(0))}else{Err("unresolved_speaker_role".into())};
    }
    if value.is_empty() || scope_marker(subject) || scope_marker(value)
        || native_words(value).iter().any(|w|w=="not")
        || (!["birthday_on","anniversary_on","married_on","event_on","due_on"].contains(&predicate) && native_words(value).iter().any(|w|w=="may"))
        || request.source_context.as_deref().is_some_and(|s|!s.trim().is_empty()) {
        return Err("unvalidated_source_clause".into());
    }
    let source=&request.request.source_text;
    let lines=native_source_lines(source);
    let mut bindings=Vec::new();
    for (index,line) in lines.iter().enumerate().filter(|(_,l)|!l.scoped && native_safe_body(l.body)) {
        for clause in native_statements(line.body) {
            for separator in ["'s name is ","’s name is "," is named "] {
                if let Some((alias,name))=clause.split_once(separator) {
                    if native_alias_name(alias) && native_name(name) && !native_words(name).iter().any(|w|w=="not") && !["I","My"].contains(&name) {
                        bindings.push(NativeBinding {alias:alias.into(),value:name.into(),line:index,speaker:line.speaker.map(str::to_owned)});
                        break;
                    }
                }
            }
        }
    }
    let (positive,negative)=if predicate=="has_constraint" && value.starts_with("allergic to ") {
        (&[" is "," am ","'m "][..],&[][..])
    } else {native_phrases(predicate)};
    for (line_index,line) in lines.iter().enumerate().filter(|(_,l)|!l.scoped && native_safe_body(l.body)) {
        if line.speaker.zip(request.attribution.as_deref().map(str::trim)).is_some_and(|(s,a)|!a.is_empty() && s!=a) {continue;}
        let mut variants:Vec<(String,String,Option<usize>)>=Vec::new();
        let direct=if ["i","my","me"].contains(&subject.to_lowercase().as_str()) {line.speaker} else {Some(subject)};
        if let Some(direct)=direct.filter(|s| native_name(s) || line.speaker==Some(*s) || (["event_on","due_on"].contains(&predicate)
            && !scope_marker(s) && s.split(' ').all(|part|!part.is_empty() && part.chars().all(|c|c.is_alphabetic() || ['\'','’','-'].contains(&c))))) {
            variants.push((direct.into(),direct.into(),None));
            if line.speaker==Some(direct) {variants.push(("I".into(),direct.into(),None));variants.push(("My".into(),direct.into(),None));}
        }
        for binding in bindings.iter().filter(|b|b.speaker.as_deref()==line.speaker && (b.value==subject || b.alias==subject)) {
            if bindings.iter().any(|other|other.alias==binding.alias && other.speaker==binding.speaker && other.value!=binding.value) {continue;}
            let lower=binding.line.min(line_index);let upper=binding.line.max(line_index);
            if !lines[lower..=upper].iter().all(|l|l.body.is_empty() || (l.speaker==line.speaker && native_safe_body(l.body))) {continue;}
            variants.push((binding.alias.clone(),binding.value.clone(),Some(binding.line)));
            variants.push((format!("{} {}",binding.alias,binding.value),binding.value.clone(),Some(binding.line)));
        }
        for clause in native_statements(line.body) {
            for (literal_subject,actual_subject,binding_line) in &variants {
                let mut assertions=Vec::new();
                for (joins,polarity) in [(positive,CanonicalFactPolarity::Positive),(negative,CanonicalFactPolarity::Negative)] {
                    for join in joins.iter().flat_map(|join|[join.to_string(),join.replace('\'',"’")]) {
                        let stem=if literal_subject=="My" && predicate=="birthday_on" {
                            format!("My{}",join.replace("'s","").replace("’s",""))
                        } else if literal_subject=="My" {continue;} else {format!("{literal_subject}{join}")};
                        for determiner in ["","the ","a ","an ","this "] {
                            if native_assertion_match(&clause,&format!("{stem}{determiner}{value}")) {assertions.push(polarity);}
                        }
                    }
                }
                if native_additional_relation(&clause,literal_subject,predicate,value,line.speaker) {
                    assertions.push(CanonicalFactPolarity::Positive);
                }
                for polarity in assertions {
                    let lower=binding_line.unwrap_or(line_index).min(line_index);let upper=binding_line.unwrap_or(line_index).max(line_index);
                    let evidence=&source[lines[lower].start..lines[upper].end];
                    if evidence.chars().count()>FactGroundingValidator::MAXIMUM_EVIDENCE_CHARACTERS
                        || !evidence.contains(actual_subject.as_str()) || !evidence.contains(value) {continue;}
                    let attribution=line.speaker.map(str::to_owned).or_else(||request.attribution.as_deref().map(str::trim).map(str::to_owned));
                    // A speaker label identifies the source of a direct assertion;
                    // it does not turn that assertion into a nested quotation.
                    let modality=if line.speaker.is_none() && attribution.as_deref().is_some_and(|s|!s.is_empty()) {
                        CanonicalFactModality::Quoted
                    } else {CanonicalFactModality::Factual};
                    let candidate=FactCandidate {subject:actual_subject.clone(),predicate:predicate.into(),object:value.into(),
                        evidence_quote:evidence.into(),confidence:0.5,assertion_kind:FactAssertionKind::Asserted,search_aliases:Vec::new(),source_attribution_proof:None};
                    let canonical=CanonicalFactNormalizer::normalize(CanonicalFactInput {candidate:&candidate,polarity,modality,attribution})
                        .map_err(|reason|format!("canonical_{reason:?}"))?;
                    return Ok((candidate,canonical));
                }
            }
        }
    }
    Err("unvalidated_source_clause".into())
}
