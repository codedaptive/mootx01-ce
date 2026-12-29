// codechi:test zit
//! The native LLMLingua path: weighted-percentile selection, force tokens, the native
//! budget counter, the installed-profile receipt and the fast decoder.

use super::support::{source_span, whitespace_token_spans, NOW_MILLIS};

use context_distill_lib::learned_evidence_compression::{
    compress, AttributedEvidenceBlock, CompressionRequest, CompressionStatus, CompressionStrategy,
    LLMLinguaScoreResult, LLMLinguaTokenizerFamily, LLMLinguaWordScore, TokenScoreRequest,
    TokenScoreResult, TokenScorer,
};

#[test]
fn microsoft_selection_weighted_percentile_and_chunk_rendering() {
    use context_distill_lib::learned_evidence_compression::*;
    let make=|source:&str,weights:&[usize],scores:&[f64],chunks:&[usize]| {
        LLMLinguaScoreResult {package_id:"reference".into(),tokenizer_id:"cl100k_base".into(),family:LLMLinguaTokenizerFamily::WordPiece,
            words:source.split_whitespace().enumerate().map(|(i,text)|LLMLinguaWordScore {
                span:source_span(source,text),text:text.into(),keep_score:scores[i],chunk_index:chunks[i],budget_token_count:weights[i]
            }).collect()}
    };
    let result=make("a b c d",&[1,1,6,1],&[0.1,0.3,0.7,1.0],&[0,0,0,0]);
    let projected=llmlingua_project(&result,"a b c d",0.5).unwrap();
    assert_eq!(projected.0,"d");assert_eq!(projected.1,vec![result.words[3].span.clone()]);
    let result=make("a b c d e f",&[1,1,1,1,1,1],&[0.1,0.2,0.7,0.8,0.9,1.0],&[0,0,1,1,2,2]);
    assert_eq!(llmlingua_project(&result,"a b c d e f",0.5).unwrap().0,"bdf");
    let result=make("a b",&[1,1],&[1.0,1.0],&[0,0]);
    assert_eq!(llmlingua_project(&result,"a b",0.1).unwrap().0,"a b");
    let result=make("a b",&[0,1],&[1.0,1.0],&[0,0]);
    assert!(llmlingua_project(&result,"a b",0.5).is_err());
}
#[test]
fn microsoft_protection_surface_forms_and_phrases() {
    use context_distill_lib::learned_evidence_compression::llmlingua_force_tokens;
    assert_eq!(llmlingua_force_tokens("Not notable; at least 5; CAN’T, maybe; not; Not; x+y + y").unwrap(),
        vec!["\n","?","Not","at least","CAN’T","maybe","not","+"]);
}

#[test]
fn native_counter_controls_early_exit_and_receipt() {
    use context_distill_lib::learned_evidence_compression::*;
    struct Native;
    impl TokenScorer for Native {
        fn count_budget_tokens(&self,text:&str)->Result<Option<usize>,String> {Ok(Some(if text=="a b" {20} else {1}))}
        fn score(&self,_:&TokenScoreRequest)->Result<TokenScoreResult,String> {Err("legacy path forbidden".into())}
        fn score_llmlingua(&self,request:&TokenScoreRequest)->Result<Option<LLMLinguaScoreResult>,String> {
            Ok(Some(LLMLinguaScoreResult {package_id:"native".into(),tokenizer_id:"cl100k_base".into(),family:LLMLinguaTokenizerFamily::WordPiece,
                words:[("a",0.1),("b",0.9)].iter().map(|(text,score)|LLMLinguaWordScore {span:source_span(&request.text,text),text:(*text).into(),keep_score:*score,chunk_index:0,budget_token_count:1}).collect()}))
        }
    }
    let block=AttributedEvidenceBlock::new("source","1","a b","source",vec![]);
    let result=compress(&CompressionRequest::new(vec![block],CompressionStrategy::LearnedPreferred,2,"cl100k_base",100),Some(&Native),NOW_MILLIS,Clone::clone);
    assert_eq!(result.status,CompressionStatus::Compressed);assert_eq!(result.blocks[0].text,"b");assert_eq!(result.actual_tokens,1);
}
#[test]
fn native_installed_profile_compression_keeps_the_receipt() {
    // The 1.0 scores stand in for provider force/digit overrides; score() fails, so a compressed result can only come from the native path.
    struct NativeProfile;
    impl TokenScorer for NativeProfile {
        fn count_budget_tokens(&self, text: &str) -> Result<Option<usize>, String> {
            Ok(Some(text.split_whitespace().count()))
        }
        fn score(&self, _: &TokenScoreRequest) -> Result<TokenScoreResult, String> {
            Err("legacy path forbidden".into())
        }
        fn score_llmlingua(&self, request: &TokenScoreRequest) -> Result<Option<LLMLinguaScoreResult>, String> {
            let scores = [0.05, 0.06, 1.0, 1.0, 0.09, 1.0, 1.0, 1.0, 0.13, 1.0, 0.15,
                0.16, 1.0, 1.0, 0.19, 0.20, 0.21, 0.22, 0.23, 0.24, 1.0, 0.26];
            let words = whitespace_token_spans(&request.text).into_iter().zip(scores).map(|(span, keep_score)| {
                LLMLinguaWordScore {
                    text: request.text[span.start_utf8_byte..span.end_utf8_byte].into(),
                    span, keep_score, chunk_index: 0, budget_token_count: 1,
                }
            }).collect();
            Ok(Some(LLMLinguaScoreResult { package_id: "test-native-profile".into(),
                tokenizer_id: "cl100k_base".into(), family: LLMLinguaTokenizerFamily::WordPiece, words }))
        }
    }

    let source = "The patient should not take more than 25 mg before breakfast. Alice may prefer tea.\nWill the dose stay below 30 mg?";
    let block = AttributedEvidenceBlock::new("native-fixture", "1", source, "test", vec![]);
    let request = CompressionRequest::new(vec![block], CompressionStrategy::LearnedPreferred, 11, "cl100k_base", 16384);
    let result = compress(&request, Some(&NativeProfile), NOW_MILLIS, |block| {
        let mut fallback = block.clone();
        fallback.text = "FALLBACK".into();
        fallback
    });
    let spans = whitespace_token_spans(source);
    let expected_spans: Vec<_> = [2, 3, 5, 6, 7, 9, 12, 13, 19, 20, 21].iter()
        .map(|&index| spans[index].clone()).collect();
    assert_eq!(result.status, CompressionStatus::Compressed);
    assert_eq!(result.reason, None);
    assert_eq!(result.strategy_applied, CompressionStrategy::LearnedPreferred);
    assert_eq!(result.provider_identity.as_deref(), Some("test-native-profile"));
    assert_eq!(result.tokenizer_budget_id, "cl100k_base");
    assert_eq!(result.requested_tokens, 11);
    assert_eq!(result.actual_tokens, 11);
    assert_eq!(result.blocks, vec![AttributedEvidenceBlock {
        source_id: "native-fixture".into(), source_revision: "1".into(),
        text: "should not more than 25 before may prefer below 30 mg?".into(),
        original_spans: expected_spans.clone(), attribution: "test".into(), protected_spans: vec![],
    }]);
    assert_eq!(result.retained_original_spans,
        std::collections::BTreeMap::from([("native-fixture".into(), expected_spans)]));
}

#[test]
fn unavailable_native_budget_is_labeled_estimate() {
    let block=AttributedEvidenceBlock::new("source","1","a b","source",vec![]);
    let result=compress(&CompressionRequest::new(vec![block],CompressionStrategy::LearnedPreferred,1,"cl100k_base",100),None,NOW_MILLIS,Clone::clone);
    assert_eq!(result.tokenizer_budget_id,"whitespace-estimate");assert_eq!(result.actual_tokens,2);
}
#[test]
fn captured_microsoft_fast_decoder_projection() {
    use context_distill_lib::learned_evidence_compression::*;
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../Tests/ContextDistillLibTests/Vectors/MicrosoftFastDecoder.json")).unwrap();
    let words=fixture["words"].as_array().unwrap().iter().map(|w|LLMLinguaWordScore {
        span:EvidenceSpan::new(w["start"].as_u64().unwrap() as usize,w["end"].as_u64().unwrap() as usize,w["startByte"].as_u64().unwrap() as usize,w["endByte"].as_u64().unwrap() as usize),
        text:w["text"].as_str().unwrap().into(),keep_score:w["score"].as_f64().unwrap(),chunk_index:w["chunk"].as_u64().unwrap() as usize,budget_token_count:w["budget"].as_u64().unwrap() as usize,
    }).collect();
    let output=LLMLinguaScoreResult {package_id:"paired-coreai".into(),tokenizer_id:"cl100k_base".into(),family:LLMLinguaTokenizerFamily::WordPiece,words};
    assert_eq!(llmlingua_project(&output,fixture["source"].as_str().unwrap(),fixture["rate"].as_f64().unwrap()).unwrap().0,fixture["expected"].as_str().unwrap());
}
#[test]
fn fast_decoder_preserves_boundary_whitespace_and_cleans_per_token() {
    use context_distill_lib::learned_evidence_compression::*;
    let decode=|tokens:&[&str],family|llmlingua_decode_tokens(&tokens.iter().map(|t|(*t).into()).collect::<Vec<_>>(),family);
    assert_eq!(decode(&["Hello",",","world","!"],LLMLinguaTokenizerFamily::WordPiece),"Hello, world!");
    assert_eq!(decode(&["##first","##tail","do not","n't","\n"],LLMLinguaTokenizerFamily::WordPiece),"##firsttail don'tn't \n");
    assert_eq!(decode(&["▁first▁word","▁next","\n"],LLMLinguaTokenizerFamily::SentencePiece),"firstword next\n");
    assert_eq!(decode(&["\n","▁next","▁"],LLMLinguaTokenizerFamily::SentencePiece),"\n next ");
}
