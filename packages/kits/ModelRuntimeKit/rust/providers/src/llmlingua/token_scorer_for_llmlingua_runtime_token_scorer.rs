use super::*;

impl TokenScorer for LLMLinguaRuntimeTokenScorer {
    fn count_budget_tokens(&self,text:&str)->Result<Option<usize>,String> {
        self.budget.as_ref().ok_or("exact cl100k_base budget asset unavailable")?.count(text).map(Some)
    }
    fn score(&self,request:&TokenScoreRequest)->Result<TokenScoreResult,String> {
        let words=self.infer(request)?;
        Ok(TokenScoreResult {package_id:self.descriptor.package_id.clone(),tokenizer_id:self.descriptor.tokenizer_hash.clone(),recipe_id:RECIPE.into(),
            covered_spans:words.iter().map(|w|w.span.clone()).collect(),
            scores:words.iter().enumerate().map(|(token_index,w)|TokenKeepScore{token_index,span:w.span.clone(),keep_score:w.mean()}).collect(),truncated:false})
    }
    fn score_llmlingua(&self,request:&TokenScoreRequest)->Result<Option<LLMLinguaScoreResult>,String> {
        let budget=self.budget.as_ref().ok_or("exact cl100k_base budget asset unavailable")?;
        let words=self.infer(request)?.into_iter().map(|word| {
            let budget_token_count=budget.count(&word.text)?;
            if budget_token_count==0 {return Err("empty word token budget".into());}
            Ok(LLMLinguaWordScore{keep_score:word.mean(),span:word.span,text:word.text,chunk_index:word.chunk,budget_token_count})
        }).collect::<Result<Vec<_>,String>>()?;
        Ok(Some(LLMLinguaScoreResult{package_id:self.descriptor.package_id.clone(),tokenizer_id:self.descriptor.tokenizer_hash.clone(),
            family:if self.descriptor.architecture.contains("xlmr") {LLMLinguaTokenizerFamily::SentencePiece} else {LLMLinguaTokenizerFamily::WordPiece},words}))
    }
}
