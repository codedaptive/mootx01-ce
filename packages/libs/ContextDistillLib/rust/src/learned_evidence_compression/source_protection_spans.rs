//! `source_protection_spans`: speaker and negation-clause protection.

use super::evidence_span::EvidenceSpan;
use super::units::units;

/// Source-derived speaker and negation-clause protection for recall consumers.
pub fn source_protection_spans(text:&str)->Vec<EvidenceSpan> {
    let words=units(text); let mut protected=Vec::new();
    if let Some(colon)=words.iter().take(12).position(|word|word.text.contains(':')) {
        let first=&words[0].span;let last=&words[colon].span;
        protected.push(EvidenceSpan::new(first.start_scalar,last.end_scalar,first.start_utf8_byte,last.end_utf8_byte));
    }
    for (index,word) in words.iter().enumerate() {
        let lower=word.text.trim_matches(|c:char|!c.is_alphanumeric() && c!='\'').to_lowercase();
        if !["not","no","never","without","cannot","can't","doesn't","didn't","isn't"].contains(&lower.as_str()) {continue;}
        let last=words[index..].iter().find(|word|word.text.chars().any(|c|".!?;".contains(c)))
            .unwrap_or_else(||words.last().unwrap());
        protected.push(EvidenceSpan::new(word.span.start_scalar,last.span.end_scalar,
            word.span.start_utf8_byte,last.span.end_utf8_byte));
    }
    protected
}
