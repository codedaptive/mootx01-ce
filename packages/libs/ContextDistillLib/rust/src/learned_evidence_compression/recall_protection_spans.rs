//! `recall_protection_spans`: answer-bearing units protected for recall.

use std::collections::BTreeSet;
use super::evidence_span::EvidenceSpan;
use super::overlap::overlap;
use super::source_protection_spans::source_protection_spans;

/// Recall protects answer-bearing units before consulting a query-independent
/// keep scorer. User turns are evidence, including terse replies whose meaning
/// is supplied by a preceding question. Keeping them whole preserves polarity,
/// values and attribution without guessing facts from model token weights.
/// For prose and assistant answers, the query selects complete source sentences
/// or a question/answer pair. This is a projection only; source bytes never change.
pub fn recall_protection_spans(text:&str,query:&str)->Vec<EvidenceSpan> {
    let chars=text.chars().collect::<Vec<_>>();
    let bytes=text.char_indices().map(|(byte,_)|byte).chain(std::iter::once(text.len())).collect::<Vec<_>>();
    let span=|a,b|EvidenceSpan::new(a,b,bytes[a],bytes[b]);
    if text.len()>131_072 {return vec![span(0,chars.len())];}
    let mut protected=source_protection_spans(text);
    // Retrieval's lexical scorer intentionally admits broad words such as
    // "about". Those words alone must not lock every prose sentence against
    // compression; only content-bearing query terms supply this protection.
    let terms=crate::terms::query_terms(query).into_iter().filter(|term|
        !["about","what","which","where","when","who","whom","whose","how","why",
          "does","did","can","could","would","should","actually"].contains(&term.as_str()))
        .collect::<BTreeSet<_>>();
    let relevant=|source:&str| {
        let source_terms=crate::terms::normalized_terms(source);
        source_terms.iter().any(|term|terms.contains(term))
            // Non-ASCII query tokens also match as raw substrings, so they skip term
            // extraction and its length gate.
            || query.split(|c:char|!c.is_alphanumeric()).filter(|term|!term.is_empty())
                .any(|term| !term.is_ascii() && source.to_lowercase().contains(&term.to_lowercase()))
    };
    let turns=crate::atoms::speaker_turns(&chars);
    if turns.is_empty() {
        for (a,b,sentence) in crate::atoms::sentence_spans(text,0) {
            let sentence_span=span(a,b);
            if relevant(&sentence) || protected.iter().any(|value|overlap(value,&sentence_span)) {
                protected.push(sentence_span);
            }
        }
    } else {
        for (index,turn) in turns.iter().enumerate() {
            if ["user","human","customer","interviewer"].contains(&turn.speaker.as_str()) {
                protected.push(span(turn.start,turn.end));
                let body=&text[bytes[turn.body_start]..bytes[turn.end]];
                if relevant(body) && body.chars().any(|c|c=='?' || c=='？') {
                    if let Some(answer)=turns.get(index+1) {
                        if ["assistant","agent","interviewee"].contains(&answer.speaker.as_str()) {
                            protected.push(span(answer.start,answer.end));
                        }
                    }
                }
            }
        }
    }
    protected
}
