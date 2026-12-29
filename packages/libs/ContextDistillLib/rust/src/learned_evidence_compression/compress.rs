//! `compress`: the learned compression branch, and its word-protection test.
//! Over 150 lines: `compress` is one function, kept whole: splitting it would change its logic.

use std::collections::BTreeSet;
use super::attributed_evidence_block::AttributedEvidenceBlock;
use super::compression_request::CompressionRequest;
use super::compression_result::CompressionResult;
use super::compression_status::CompressionStatus;
use super::compression_strategy::CompressionStrategy;
use super::scorer_deadline_allowance_millis::SCORER_DEADLINE_ALLOWANCE_MILLIS;
use super::token_score_request::TokenScoreRequest;
use super::token_scorer::TokenScorer;
use super::units::{Unit, units};
use super::budget_count::budget_count;
use super::fallback::fallback;
use super::llmlingua_project::llmlingua_project;
use super::overlap::overlap;
use super::recall_protection_spans::recall_protection_spans;
use super::receipt::receipt;
use super::valid::valid;

fn protects(word:&str,first:bool)->bool {
    let lower=word.trim_matches(|c:char|c.is_ascii_punctuation()).to_lowercase();
    if ["not","no","never","without","cannot","can't","doesn't","didn't","isn't"].contains(&lower.as_str()) {return true;}
    if word.chars().any(|c|c.is_numeric()) {return true;}
    if first && word.ends_with(':') {return true;}
    word.chars().find(|c|c.is_alphabetic()).is_some_and(|c|c.is_uppercase())
}

/// The only learned branch; no model or storage dependency enters this Lib.
/// `now_millis` is the caller's Unix epoch time in milliseconds; every scorer
/// deadline adds [`SCORER_DEADLINE_ALLOWANCE_MILLIS`] with saturation.
pub fn compress<F>(
    request: &CompressionRequest,
    scorer: Option<&dyn TokenScorer>,
    now_millis: i64,
    deterministic: F,
) -> CompressionResult
where
    F: Fn(&AttributedEvidenceBlock) -> AttributedEvidenceBlock,
{
    let originals=&request.blocks;
    if request.target_tokens==0 || request.work_limit==0 || request.tokenizer_budget_id.is_empty()
        || originals.len()>32 || originals.iter().any(|block|block.source_id.is_empty()
            || block.source_revision.is_empty()) {
        return fallback(request,scorer,&deterministic,"invalid or exhausted compression budget");
    }
    if request.strategy==CompressionStrategy::Deterministic {
        return fallback(request,scorer,&deterministic,"deterministic base selected");
    }
    let Some(provider_scorer)=scorer else {return fallback(request,scorer,&deterministic,"learned provider unavailable");};
    let mut original_tokens=0;
    for block in originals {
        match provider_scorer.count_budget_tokens(&block.text) {
            Ok(exact)=>original_tokens+=exact.unwrap_or_else(||units(&block.text).len()),
            Err(reason)=>return fallback(request,scorer,&deterministic,&format!("budget tokenizer unavailable: {reason}")),
        }
    }
    if request.retention_rate.is_none() && original_tokens<=request.target_tokens {
        return receipt(request,scorer,originals.clone(),request.strategy,CompressionStatus::Unchanged,None,None);
    }
    let rate=request.retention_rate.unwrap_or((request.target_tokens as f64 / original_tokens.max(1) as f64).min(1.0));
    if !rate.is_finite() || rate<=0.0 || rate>1.0 {return fallback(request,scorer,&deterministic,"invalid retention rate");}
    let mut native_blocks=Vec::new();
    struct Scored { block:AttributedEvidenceBlock,units:Vec<Unit>,keep:BTreeSet<usize>, labels:Vec<Vec<usize>> }
    let mut scored=Vec::<Scored>::new();let mut candidates=Vec::<(usize,usize,f64)>::new();
    let mut provider=None::<String>;let mut remaining_work=request.work_limit;
    for (block_index,block) in originals.iter().enumerate() {
        let words=units(&block.text);
        if words.len()>remaining_work {return fallback(request,scorer,&deterministic,"token-score work bound exceeded");}
        remaining_work-=words.len();
        let mut protected=block.protected_spans.clone();
        if let Some(query)=&request.query {protected.extend(recall_protection_spans(&block.text,query));}
        let native_request=TokenScoreRequest {block_id:block.source_id.clone(),text:block.text.clone(),
            protected_spans:block.protected_spans.clone(),
            deadline_millis:now_millis.saturating_add(SCORER_DEADLINE_ALLOWANCE_MILLIS)};
        match provider_scorer.score_llmlingua(&native_request) {
            Ok(Some(native))=> {
                if !scored.is_empty() || provider.as_ref().is_some_and(|id|id!=&native.package_id) {
                    return fallback(request,scorer,&deterministic,"mixed compression recipes");
                }
                provider=Some(native.package_id.clone());
                let (text,spans)=match llmlingua_project(&native,&block.text,rate) {
                    Ok(value)=>value, Err(reason)=>return fallback(request,scorer,&deterministic,&format!("learned provider failed: {reason}")),
                };
                native_blocks.push(AttributedEvidenceBlock {text,original_spans:spans,..block.clone()});
                continue;
            }
            Ok(None)=> {},
            Err(reason)=>return fallback(request,scorer,&deterministic,&format!("learned provider failed: {reason}")),
        }
        if !native_blocks.is_empty() {return fallback(request,scorer,&deterministic,"mixed compression recipes");}
        let output=match provider_scorer.score(&TokenScoreRequest {block_id:block.source_id.clone(),text:block.text.clone(),
            protected_spans:protected.clone(),
            deadline_millis:now_millis.saturating_add(SCORER_DEADLINE_ALLOWANCE_MILLIS)}) {
            Ok(output)=>output,Err(reason)=>return fallback(request,scorer,&deterministic,&format!("learned provider failed: {reason}")) };
        if output.truncated || output.package_id.is_empty() || output.tokenizer_id.is_empty()
            || output.recipe_id.is_empty() || !valid(&output,&block.text)
            || provider.as_ref().is_some_and(|id|id!=&output.package_id) {
            return fallback(request,scorer,&deterministic,"invalid token-score coverage or provider identity");
        }
        provider=Some(output.package_id.clone());let mut keep=BTreeSet::new();
        for (index,word) in words.iter().enumerate() {
            let best=output.scores.iter().filter(|score|overlap(&score.span,&word.span))
                .map(|score|score.keep_score).reduce(f64::max);
            let Some(best)=best else {return fallback(request,scorer,&deterministic,"uncovered source word");};
            if protected.iter().any(|span|overlap(span,&word.span))
                || (request.query.is_none() && protects(&word.text,index==0)) {keep.insert(index);}
            else {candidates.push((block_index,index,best));}
        }
        let mut labels=vec![Vec::new();words.len()];
        for turn in crate::atoms::speaker_turns(&block.text.chars().collect::<Vec<_>>()) {
            let speaker=words.iter().enumerate().filter_map(|(index,word)|
                (word.span.start_scalar>=turn.start && word.span.start_scalar<turn.body_start).then_some(index))
                .collect::<Vec<_>>();
            for (index,word) in words.iter().enumerate() {
                if word.span.start_scalar>=turn.start && word.span.start_scalar<turn.end {labels[index]=speaker.clone();}
            }
        }
        for index in keep.clone() {keep.extend(labels[index].iter().copied());}
        scored.push(Scored {block:block.clone(),units:words,keep,labels});
    }
    if native_blocks.len()==originals.len() {
        let exceeds_budget=budget_count(&native_blocks,scorer)>request.target_tokens;
        return receipt(request,scorer,native_blocks,request.strategy,
            if exceeds_budget {CompressionStatus::BudgetUnmet} else {CompressionStatus::Compressed},
            exceeds_budget.then(||"Microsoft percentile selection exceeds requested token budget".into()),provider);
    }
    // Equal scores keep source order; -0.0 ranks as 0.0.
    candidates.sort_by(|a,b| {
        let a_score=if a.2==0.0 {0.0} else {a.2};
        let b_score=if b.2==0.0 {0.0} else {b.2};
        b_score.total_cmp(&a_score).then_with(||(a.0,a.1).cmp(&(b.0,b.1)))
    });
    fn cost(keep:&BTreeSet<usize>)->usize {
        let indices=keep.iter().copied().collect::<Vec<_>>();
        indices.len()+indices.windows(2).filter(|pair|pair[1]>pair[0]+1).count()
    }
    for (block,unit,_) in candidates {
        let previous=scored[block].keep.clone();
        scored[block].keep.insert(unit);
        let labels=scored[block].labels[unit].clone();
        scored[block].keep.extend(labels);
        if scored.iter().map(|item|cost(&item.keep)).sum::<usize>()>request.target_tokens {
            scored[block].keep=previous;
        }
    }
    let budget_unmet=scored.iter().map(|item|cost(&item.keep)).sum::<usize>()>request.target_tokens;
    let blocks=scored.into_iter().map(|item| {
        let mut text=String::new();let mut spans=Vec::new();let mut previous:Option<usize>=None;
        for index in item.keep {let word=&item.units[index];
            if let Some(last)=previous {
                if index==last+1 {
                    text.push_str(&item.block.text[item.units[last].span.end_utf8_byte..word.span.start_utf8_byte]);
                } else {
                    let gap=&item.block.text[item.units[last].span.end_utf8_byte..word.span.start_utf8_byte];
                    text.push_str(if gap.contains('\n') {"\n…\n"} else {" … "});
                }
            }
            text.push_str(&word.text);spans.push(word.span.clone());previous=Some(index);
        }
        AttributedEvidenceBlock {text,original_spans:spans,..item.block}
    }).collect();
    receipt(request,scorer,blocks,request.strategy,
        if budget_unmet {CompressionStatus::BudgetUnmet} else {CompressionStatus::Compressed},
        budget_unmet.then(||"protected content exceeds requested budget".into()),provider)
}
