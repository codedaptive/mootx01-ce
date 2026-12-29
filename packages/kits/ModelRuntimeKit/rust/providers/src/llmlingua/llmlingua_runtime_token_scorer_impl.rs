use super::*;

impl LLMLinguaRuntimeTokenScorer {
    pub fn new(manager:Arc<ModelRuntimeManager>, descriptor:ModelPackageDescriptor,
        tokenizer_path:&Path, owner_id:impl Into<String>) -> Result<Self,RuntimeFailure> {
        if !["llmlingua2-mbert-onnx", "llmlingua2-xlmr-onnx"].contains(&descriptor.architecture.as_str()) {
            return Err(RuntimeFailure::UnsupportedPackage);
        }
        if descriptor.architecture == "llmlingua2-xlmr-onnx" {
            check_xlm_tokenizer_pin(tokenizer_path).map_err(|_|RuntimeFailure::AssetMismatch)?;
        }
        let mut tokenizer=Tokenizer::from_file(tokenizer_path).map_err(|_|RuntimeFailure::AssetMismatch)?;
        tokenizer.with_truncation(None).map_err(|_|RuntimeFailure::AssetMismatch)?;
        tokenizer.with_padding(None);
        Ok(Self {manager,descriptor,tokenizer,owner_id:owner_id.into(),budget:None})
    }
    /// As `new`, and also loads the exact cl100k_base budget tokenizer from `budget_path`, which enables
    /// `count_budget_tokens` and `score_llmlingua`. Any budget load failure (hash mismatch, malformed or
    /// duplicate rank, wrong rank count) becomes `AssetMismatch`; the cause is discarded. `new` errors first.
    pub fn new_with_budget(manager:Arc<ModelRuntimeManager>, descriptor:ModelPackageDescriptor,
        tokenizer_path:&Path, budget_path:&Path, owner_id:impl Into<String>) -> Result<Self,RuntimeFailure> {
        let mut scorer=Self::new(manager,descriptor,tokenizer_path,owner_id)?;
        scorer.budget=Some(LLMLinguaBudgetTokenizer::load(budget_path).map_err(|_|RuntimeFailure::AssetMismatch)?);
        Ok(scorer)
    }
    pub(super) fn infer(&self, request:&TokenScoreRequest)->Result<Vec<Word>,String> {
        let xlm=self.descriptor.architecture.contains("xlmr");
        // `llmlingua_force_tokens` (ContextDistillLib) returns at most 100 forms, or errors.
        let forces=llmlingua_force_tokens(&request.text)?;
        // The alias spellings [NEW0]...[NEW99] are reserved: source that already contains one
        // would collide with an alias, so it is refused.
        if (0..100).any(|i|request.text.contains(&format!("[NEW{i}]"))) {return Err("source collides with reserved force alias".into());}
        let mut tokenizer=self.tokenizer.clone();
        // Alias i takes id base + i, the first ids after the base vocabulary: 119547 for mBERT,
        // 250002 for XLM-R.
        let base=if xlm {250002} else {119547};
        // Register all 100 aliases in checkpoint embedding order, including gaps
        // for protected forms which already occupy one token.
        tokenizer.add_special_tokens(&(0..100).map(|i|AddedToken::from(format!("[NEW{i}]"),true)).collect::<Vec<_>>());
        for index in 0..100 {
            if tokenizer.token_to_id(&format!("[NEW{index}]"))!=Some(base+index) {return Err("force alias vocabulary mismatch".into());}
        }
        let mut mapped=MappedText::new(&request.text);
        let mut originals=std::collections::HashMap::new();
        for (index,form) in forces.iter().enumerate() {
            let count=self.tokenizer.encode(form.as_str(),false).map_err(|e|e.to_string())?.len();
            if count!=1 {
                let alias=format!("[NEW{index}]");
                mapped.replace(form,&alias);
                originals.insert(alias,form.clone());
            }
        }
        let encoding=tokenizer.encode(mapped.text.as_str(),false).map_err(|e|e.to_string())?;
        if encoding.is_empty() {return Ok(vec![]);}
        let specials:&[u32]=if xlm {&[0,1,2,3,250001]} else {&[0,100,101,102,103]};
        if encoding.get_ids().iter().any(|id|specials.contains(id)) {return Err("source contains unknown or reserved model token".into());}
        let spans=encoding.get_offsets().iter().map(|&(a,b)|mapped.span(a,b,&request.text)).collect::<Result<Vec<_>,_>>()?;
        let tokens=encoding.get_tokens();
        let digits=onig::Regex::new(r"\p{Nd}").map_err(|e|e.to_string())?;
        let ranges=token_windows(tokens,&originals);
        let call=(|| -> Result<Vec<Word>,RuntimeFailure> {
            self.manager.register(self.descriptor.clone())?;
            let lease=self.manager.reserve(RuntimeReserveRequest {owner_id:self.owner_id.clone(),
                package_id:self.descriptor.package_id.clone(),priority:RuntimePriority::Foreground,
                request_bytes:0,deadline_millis:request.deadline_millis})?;
            let answer=(|| {
                let session=self.manager.session(&self.descriptor.package_id,&lease)?;
                let mut words:Vec<Word>=Vec::new();
                for (chunk,range) in ranges.into_iter().enumerate() {
                    let (bos,eos)=dataset_delimiters(xlm);
                    // Upstream reconstructs a chunk string then tokenizes it again.
                    // Preserve original coordinates only when this round trip is exact;
                    // otherwise the caller uses the complete deterministic fallback.
                    let decoded=tokenizer.get_decoder().ok_or(RuntimeFailure::AssetMismatch)?
                        .decode(tokens[range.clone()].to_vec()).map_err(|_|RuntimeFailure::InferenceFailed)?;
                    let retokenized=tokenizer.encode(decoded.as_str(),false).map_err(|_|RuntimeFailure::InferenceFailed)?;
                    if retokenized.get_ids()!=&encoding.get_ids()[range.clone()] {return Err(RuntimeFailure::InferenceFailed);}
                    let mut window=vec![bos];window.extend_from_slice(retokenized.get_ids());window.push(eos);
                    window.truncate(MAX_TOKENS);
                    let input=serde_json::json!({"ids":window,"truncated_eos":range.len()==511});
                    let generation=self.manager.generate(&session,&StructuredGenerationRequest {
                        request_id:Uuid::new_v4(),rendered_input:serde_json::to_vec(&input).map_err(|_|RuntimeFailure::InferenceFailed)?,
                        maximum_output_tokens:MAX_TOKENS,deadline_millis:request.deadline_millis})?;
                    if generation.stop_reason!="token-scores" {return Err(RuntimeFailure::InferenceFailed);}
                    let result:ScoreOutput=serde_json::from_slice(&generation.bytes).map_err(|_|RuntimeFailure::InferenceFailed)?;
                    if result.scores.len()!=window.len() || result.scores.iter().any(|v|!v.is_finite() || !(0.0..=1.0).contains(v)) {
                        return Err(RuntimeFailure::InferenceFailed);
                    }
                    for index in range.clone() {
                        let token=&tokens[index];let span=&spans[index];
                        let pure=if xlm {token.trim_start_matches('▁')} else {token.trim_start_matches('#')};
                        let forced=forces.iter().any(|v|v==pure) || originals.contains_key(token);
                        let begins=index==range.start || forced || if xlm {token.starts_with('▁') || (token.len()==1 && token.as_bytes()[0].is_ascii_punctuation())} else {!token.starts_with("##")};
                        let restored=originals.get(token).unwrap_or(token);
                        let protected=request.protected_spans.iter().any(|p|p.start_scalar<span.end_scalar && span.start_scalar<p.end_scalar);
                        let probability=if forced || protected || digits.find(restored).is_some() {1.0} else {result.scores[index-range.start+1]};
                        if begins {
                            words.push(Word{span:span.clone(),text:restored.clone(),probabilities:vec![probability],chunk});
                        } else {
                            let last=words.last_mut().ok_or(RuntimeFailure::InferenceFailed)?;
                            last.span.end_scalar=last.span.end_scalar.max(span.end_scalar);
                            last.span.end_utf8_byte=last.span.end_utf8_byte.max(span.end_utf8_byte);
                            last.text.push_str(pure);last.probabilities.push(probability);
                        }
                    }
                }
                Ok(words)
            })();
            self.manager.release(&lease);answer
        })();
        call.map_err(|e|e.to_string())
    }
}
