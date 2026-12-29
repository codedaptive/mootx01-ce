// codechi:test rit
use super::support::{env, file, texts, wing_id};

#[test]
fn capture_batch_folds_the_same_lexicon_counts_as_single_captures() {
    let texts = texts("fold", 3);
    let counts = |batched: bool| {
        let mut env = env();
        if batched { file(&mut env, "fold", "notes", &texts); }
        else { for text in &texts { file(&mut env, "fold", "notes", std::slice::from_ref(text)); } }
        let model = format!("ppmi-v1/{}", wing_id(&env, "fold"));
        let row = corpus_kit::corpus_provider_counts_store::CorpusProviderCountsStore::new(env.backing.clone())
            .load(&model, "wing-lexicon-current-v1").unwrap().expect("folded counts");
        let state: serde_json::Value = serde_json::from_slice(&row.counts).unwrap();
        (state["pairs"].clone(), row.document_count, row.vocab_size)
    };
    let batched = counts(true);
    assert_eq!(batched.1, 3);
    assert_eq!(batched, counts(false));
}
