// codechi:test zut
use super::*;
use model_runtime_kit::now_millis;
use std::path::PathBuf;
#[test]
fn the_token_scorer_reports_the_word_mean_v2_recipe() {
    use tokenizers::models::wordpiece::WordPiece;
    use tokenizers::pre_tokenizers::whitespace::Whitespace;

    let vocab: serde_json::Map<String, serde_json::Value> = (0..119_547u32)
        .map(|id| {
            let token = match id {
                0 => "[PAD]".to_owned(),
                100 => "[UNK]".to_owned(),
                101 => "[CLS]".to_owned(),
                102 => "[SEP]".to_owned(),
                103 => "[MASK]".to_owned(),
                _ => format!("filler{id}"),
            };
            (token, id.into())
        }).collect();
    let model: WordPiece = serde_json::from_value(serde_json::json!({
        "unk_token": "[UNK]", "continuing_subword_prefix": "##",
        "max_input_chars_per_word": 100, "vocab": vocab
    })).unwrap();
    let mut tokenizer = Tokenizer::new(model);
    tokenizer.with_pre_tokenizer(Some(Whitespace::default()));
    tokenizer.with_decoder(Some(tokenizers::decoders::wordpiece::WordPiece::default()));
    let descriptor = ModelPackageDescriptor {
        package_id: "test".into(), checkpoint_revision: "test".into(),
        tokenizer_hash: "test".into(), architecture: "llmlingua2-mbert-onnx".into(),
        precision: "test".into(), backend_abi: "test".into(), adapter_version: "1".into(),
        supported_task_kinds: Default::default(), languages: Default::default(),
        input_limit: 0, output_limit: 0, installed_bytes: 0, estimated_peak_bytes: 0, assets: vec![],
    };
    let manager = Arc::new(ModelRuntimeManager::new(0, model_runtime_kit::RuntimeHostPolicy::Inline,
        Arc::new(crate::LLMLinguaOnnxBackendFactory::default()), 0));
    let scorer = LLMLinguaRuntimeTokenScorer { manager, descriptor, tokenizer, owner_id: "test".into(), budget: None };
    // Empty input returns before the manager needs a model.
    let result = <LLMLinguaRuntimeTokenScorer as TokenScorer>::score(&scorer, &TokenScoreRequest {
        block_id: "test".into(), text: String::new(), protected_spans: vec![], deadline_millis: 0,
    }).unwrap();
    assert_eq!(result.recipe_id, "llmlingua2-word-mean-v2");
    assert!(result.scores.is_empty());
}
#[test]
fn delimiters_are_the_tokenizers_own_ids() {
    assert_eq!(dataset_delimiters(false),(101,102));
    assert_eq!(dataset_delimiters(true),(0,2));
}
#[test]
fn sentence_windows_cover_every_token_once() {
    let mut tokens=vec!["word".to_owned();1600];tokens[499]=".".into();
    let ranges=token_windows(&tokens,&Default::default());let mut seen=vec![0;tokens.len()];
    assert_eq!(ranges[0],0..500);
    for range in ranges {assert!(range.len()<=511);for i in range {seen[i]+=1;}}
    assert!(seen.iter().all(|n|*n==1));
}
#[test]
fn upstream_inclusive_boundary_keeps_all_content() {
    let tokens=vec!["word".to_owned();1022];
    assert_eq!(token_windows(&tokens,&Default::default()),vec![0..511,511..1022]);
}
#[test]
fn alias_mapping_restores_multilingual_source_coordinates() {
    let source="東京: not yet\nZoë";let mut mapped=MappedText::new(source);
    mapped.replace("not yet","[NEW2]");mapped.replace("\n","[NEW0]");
    let start=mapped.text.find("[NEW2]").unwrap();
    let span=mapped.span(start,start+6,source).unwrap();
    assert_eq!(&source[span.start_utf8_byte..span.end_utf8_byte],"not yet");
    let newline=mapped.text.find("[NEW0]").unwrap();
    let span=mapped.span(newline,newline+6,source).unwrap();
    assert_eq!(&source[span.start_utf8_byte..span.end_utf8_byte],"\n");
}
#[test]
#[ignore = "requires upstream chunk fixtures and local checkpoint tokenizer assets"]
fn upstream_boundary_fixture_matches_inputs_or_rejects_loss() {
    let fixtures=PathBuf::from(std::env::var_os("LLMLINGUA_BOUNDARY_DIR").expect("boundary fixtures"));
    let assets=PathBuf::from(std::env::var_os("LLMLINGUA_MODEL_ASSET_ROOT").expect("model assets"));
    for (family,folder,xlm) in [("mbert","mbert-fp16",false),("xlmr","xlm-roberta-large-fp32",true)] {
        let fixture:serde_json::Value=serde_json::from_slice(&std::fs::read(fixtures.join(format!("{family}-chunk-boundary.json"))).unwrap()).unwrap();
        let mut tokenizer=Tokenizer::from_file(assets.join(folder).join("tokenizer.json")).unwrap();
        tokenizer.with_truncation(None).unwrap();tokenizer.with_padding(None);
        let encoded=tokenizer.encode(fixture["source"].as_str().unwrap(),false).unwrap();
        let ranges=token_windows(encoded.get_tokens(),&Default::default());
        let expected=fixture["chunks"].as_array().unwrap();assert_eq!(ranges.len(),expected.len());
        let mut safe=0;let mut refused=0;
        for (range,chunk) in ranges.iter().zip(expected) {
            let decoded=tokenizer.get_decoder().unwrap().decode(encoded.get_tokens()[range.clone()].to_vec()).unwrap();
            assert_eq!(decoded,chunk["text"].as_str().unwrap());
            let reencoded=tokenizer.encode(decoded,false).unwrap();
            let ids:Vec<u32>=serde_json::from_value(chunk["retokenized_ids"].clone()).unwrap();
            assert_eq!(reencoded.get_ids(),ids.as_slice());
            if ids.as_slice()!=&encoded.get_ids()[range.clone()] {refused+=1;continue;}
            let (bos,eos)=dataset_delimiters(xlm);let pad=if xlm {1} else {0};
            let mut input=vec![bos];input.extend_from_slice(&ids);input.push(eos);input.truncate(512);
            let valid=input.len();input.resize(512,pad);
            let mut mask=vec![1u32;valid];mask.resize(512,0);
            let recorded:Vec<u32>=serde_json::from_value(chunk["input_ids"].clone()).unwrap();
            assert_eq!(mask,serde_json::from_value::<Vec<u32>>(chunk["attention_mask"].clone()).unwrap());
            if xlm {
                let body=if valid==512 {1..512} else {1..valid-1};
                assert_eq!(input[body.clone()],recorded[body]);
                assert_eq!(input[0],0);
                if valid<512 {assert_eq!(input[valid-1],2);}
                assert!(input[valid..].iter().all(|&id|id==1));
            } else {assert_eq!(input,recorded);}
            safe+=1;
        }
        assert!(safe>0,"{family}: no safe input matched");
        assert!(refused>0,"{family}: expected changed boundary rejection");
    }
}
#[test]
#[ignore = "requires installed ONNX Runtime, exported model, tokenizer and cl100k assets"]
fn native_scorer_preserves_protection_and_covers_all_windows() {
    let root=PathBuf::from(std::env::var_os("LLMLINGUA_ONNX_PROOF_DIR").expect("proof directory"));
    let tokenizer=PathBuf::from(std::env::var_os("LLMLINGUA_TOKENIZER_PATH").expect("tokenizer"));
    let budget=PathBuf::from(std::env::var_os("LLMLINGUA_BUDGET_PATH").expect("cl100k asset"));
    let assets:Vec<model_runtime_kit::ModelAsset>=serde_json::from_slice(&std::fs::read(root.join("assets.json")).unwrap()).unwrap();
    let mut descriptor=ModelPackageDescriptor{package_id:String::new(),checkpoint_revision:"native-scorer-proof".into(),
        tokenizer_hash:String::new(),architecture:"llmlingua2-mbert-onnx".into(),precision:"dynamic-int8-w8a8".into(),
        backend_abi:"onnx-llmlingua2-token-scores-v2".into(),adapter_version:"1".into(),
        supported_task_kinds:["token-scoring".into(),"structured-generation".into()].into_iter().collect(),
        languages:["multilingual".into()].into_iter().collect(),input_limit:16384,output_limit:512,
        installed_bytes:assets.iter().map(|a|a.bytes).sum(),estimated_peak_bytes:2_000_000_000,assets};
    descriptor.package_id=descriptor.derived_package_id().unwrap();
    let manager=Arc::new(ModelRuntimeManager::new(3_000_000_000,model_runtime_kit::RuntimeHostPolicy::Inline,
        Arc::new(crate::LLMLinguaOnnxBackendFactory::default()),0));
    let scorer=LLMLinguaRuntimeTokenScorer::new_with_budget(manager,descriptor,&tokenizer,&budget,"native-proof").unwrap();
    let source="Jane may not attend before October 12.\n".repeat(70);
    let request=TokenScoreRequest{block_id:"native-proof".into(),text:source.clone(),protected_spans:vec![],deadline_millis:now_millis()+180_000};
    let result=scorer.score_llmlingua(&request).unwrap().unwrap();
    assert!(result.words.last().unwrap().chunk_index>0);
    let mut previous=0;
    for word in &result.words {
        assert!(word.budget_token_count>0 && word.keep_score.is_finite());
        assert!(source[previous..word.span.start_utf8_byte].chars().all(char::is_whitespace));
        previous=word.span.end_utf8_byte;
        if ["may","not","before","12","\n"].contains(&word.text.as_str()) {assert_eq!(word.keep_score,1.0);}
    }
    assert!(source[previous..].chars().all(char::is_whitespace));
    assert_eq!(scorer.count_budget_tokens(&source).unwrap(),Some(scorer.budget.as_ref().unwrap().count(&source).unwrap()));
}
