//! `llmlingua_project`: the LLMLingua keep projection over scored words.

use crate::python_text::is_python_whitespace;
use super::evidence_span::EvidenceSpan;
use super::llm_lingua_score_result::LLMLinguaScoreResult;
use super::llmlingua_decode_tokens::llmlingua_decode_tokens;

/// Microsoft __compress: cl100k-weighted linear percentile per chunk, strict
/// threshold comparison, model-token rendering, and concatenation of all chunks.
/// A cl100k weight of 0 or above 131072 is rejected with an error, never substituted.
pub fn llmlingua_project(result:&LLMLinguaScoreResult,source:&str,rate:f64)
    ->Result<(String,Vec<EvidenceSpan>),String> {
    if !rate.is_finite() || rate<=0.0 || rate>1.0 || result.package_id.is_empty() || result.tokenizer_id.is_empty() {
        return Err("invalid native score identity or retention".into());
    }
    let bytes=source.char_indices().map(|(byte,_)|byte).chain(std::iter::once(source.len())).collect::<Vec<_>>();
    let mut last_end=0;let mut last_chunk=0;
    for word in &result.words {
        let s=&word.span;
        if word.text.is_empty() || !word.keep_score.is_finite() || !(0.0..=1.0).contains(&word.keep_score)
            || word.budget_token_count==0 || word.budget_token_count>131_072
            || word.chunk_index<last_chunk || word.chunk_index>last_chunk+1
            || s.start_scalar<last_end || s.end_scalar<=s.start_scalar || s.end_scalar>=bytes.len()
            || s.start_utf8_byte!=bytes[s.start_scalar] || s.end_utf8_byte!=bytes[s.end_scalar]
            || !source[bytes[last_end]..bytes[s.start_scalar]].chars().all(is_python_whitespace) {
            return Err("invalid native word coverage or cl100k weights".into());
        }
        last_end=s.end_scalar;last_chunk=word.chunk_index;
    }
    if !source[bytes[last_end]..].chars().all(is_python_whitespace) {return Err("incomplete native word coverage".into());}
    if rate==1.0 {return Ok((source.into(),result.words.iter().map(|w|w.span.clone()).collect()));}
    let mut rendered=String::new();let mut retained=Vec::new();
    for chunk in 0..=last_chunk {
        let words=result.words.iter().filter(|w|w.chunk_index==chunk).collect::<Vec<_>>();
        if words.is_empty() {continue;}
        let mut sorted=words.clone();sorted.sort_by(|a,b|a.keep_score.total_cmp(&b.keep_score));
        let total=sorted.iter().try_fold(0usize,|n,w|n.checked_add(w.budget_token_count)).ok_or("native percentile overflow")?;
        if total>1_000_000 {return Err("native percentile work bound exceeded".into());}
        let percentile=((100.0*(1.0-rate)+1.0) as usize).min(100);
        let rank=(total-1) as f64*percentile as f64/100.0;
        let value=|index:usize| {let mut end=0; for w in &sorted {end+=w.budget_token_count;if index<end {return w.keep_score;}} sorted.last().unwrap().keep_score};
        let lo=rank.floor() as usize;let hi=rank.ceil() as usize;
        let threshold=value(lo)+(value(hi)-value(lo))*(rank-lo as f64);
        let kept=words.into_iter().filter(|w|w.keep_score>threshold || (threshold==1.0 && w.keep_score==1.0)).collect::<Vec<_>>();
        retained.extend(kept.iter().map(|w|w.span.clone()));
        let strings=kept.iter().map(|w|w.text.clone()).collect::<Vec<_>>();
        rendered.push_str(&llmlingua_decode_tokens(&strings,result.family));
    }
    Ok((rendered,retained))
}
