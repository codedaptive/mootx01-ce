//! Sparse directed PPMI for wing lexicons. The corpus owns tokenization,
//! cohort admission, revision accounting and publication.
use std::collections::BTreeMap;

#[derive(Clone,Debug,PartialEq,Eq)]
pub struct DirectedPairCount {
    pub source_term_id:String,pub context_term_id:String,pub count:u64,
}
#[derive(Clone,Debug)]
pub struct PPMIRequest {
    pub counts:Vec<DirectedPairCount>,pub keep:usize,pub alpha:f64,pub work_limit:usize,
}
impl PPMIRequest {
    pub fn new(counts:Vec<DirectedPairCount>)->Self {
        Self {counts,keep:32,alpha:0.75,work_limit:1_000_000}
    }
}
#[derive(Clone,Debug,PartialEq)]
pub struct PPMINeighbour {pub term_id:String,pub score:f64}
#[derive(Clone,Debug,PartialEq)]
pub struct PPMIResult {
    pub neighbours:BTreeMap<String,Vec<PPMINeighbour>>,
    pub completed:bool,pub consumed_work:usize,pub reason:Option<String>,
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum PPMIError {InvalidRequest,InconsistentPair,CountOverflow,NonFinite}

pub fn neighbours(request:&PPMIRequest)->Result<PPMIResult,PPMIError> {
    if request.keep==0 || request.keep>32 || !request.alpha.is_finite()
        || request.alpha<=0.0 || request.alpha>1.0 {
        return Err(PPMIError::InvalidRequest);
    }
    let mut pairs:BTreeMap<String,BTreeMap<String,u64>>=BTreeMap::new();
    for item in &request.counts {
        if item.source_term_id.is_empty() || item.context_term_id.is_empty() {
            return Err(PPMIError::InvalidRequest);
        }
        let contexts=pairs.entry(item.source_term_id.clone()).or_default();
        if contexts.get(&item.context_term_id).is_some_and(|old|*old!=item.count) {
            return Err(PPMIError::InconsistentPair);
        }
        contexts.insert(item.context_term_id.clone(),item.count);
    }
    let pair_count=pairs.values().try_fold(0usize,|sum,contexts|sum.checked_add(contexts.len()))
        .ok_or(PPMIError::CountOverflow)?;
    if pair_count>request.work_limit/2 {
        return Ok(PPMIResult {neighbours:BTreeMap::new(),completed:false,
            consumed_work:request.work_limit,reason:Some("workLimit".into())});
    }
    if pair_count==0 {
        return Ok(PPMIResult {neighbours:BTreeMap::new(),completed:true,consumed_work:0,reason:None});
    }
    let mut rows:BTreeMap<String,u64>=BTreeMap::new();
    let mut columns:BTreeMap<String,u64>=BTreeMap::new();
    for (source,contexts) in &pairs {
        for (context,count) in contexts {
            let next=rows.get(source).copied().unwrap_or(0).checked_add(*count)
                .ok_or(PPMIError::CountOverflow)?;
            rows.insert(source.clone(),next);
            let next=columns.get(context).copied().unwrap_or(0).checked_add(*count)
                .ok_or(PPMIError::CountOverflow)?;
            columns.insert(context.clone(),next);
        }
    }
    let z=columns.values().map(|count|(*count as f64).powf(request.alpha)).sum::<f64>();
    if !z.is_finite() {return Err(PPMIError::NonFinite);}
    let mut result=BTreeMap::new();
    for (source,contexts) in &pairs {
        let row=rows[source];
        if row==0 {continue;}
        let mut selected=Vec::new();
        for (context,count) in contexts {
            let column=columns[context];
            if *count==0 || column==0 || z==0.0 {continue;}
            let score=(((*count as f64).log2()+z.log2())
                -(row as f64).log2()-request.alpha*(column as f64).log2()).max(0.0);
            if !score.is_finite() {return Err(PPMIError::NonFinite);}
            if score>0.0 {selected.push(PPMINeighbour {term_id:context.clone(),score});}
        }
        selected.sort_by(|a,b|b.score.total_cmp(&a.score).then_with(||a.term_id.cmp(&b.term_id)));
        selected.truncate(request.keep);
        if !selected.is_empty() {result.insert(source.clone(),selected);}
    }
    Ok(PPMIResult {neighbours:result,completed:true,consumed_work:pair_count*2,reason:None})
}

pub fn encode(score:f64)->Result<i16,PPMIError> {
    if !score.is_finite() || score<0.0 {return Err(PPMIError::NonFinite);}
    Ok(((score*1_000.0).round().min(32_767.0)) as i16)
}
