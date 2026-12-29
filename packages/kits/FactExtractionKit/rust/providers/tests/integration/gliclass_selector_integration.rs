use fact_extraction_kit_providers::gliclass_runtime::{prompt_ids, PromptTokens};

use crate::gliclass_selector_fixture::{metaspace_tokenizer, strings, tokenizer, u32s, vector};

#[test]
fn prompt_tokens_are_read_from_the_tokenizer() {
    let rows = [
        ("English", tokenizer(), PromptTokens { open: 50_281, close: 50_282, label: 50_368, separator: 50_369, pad: 50_283,
            open_token: "[CLS]".into(), close_token: "[SEP]".into() }),
        ("Metaspace", metaspace_tokenizer(), PromptTokens { open: 2, close: 1, label: 310, separator: 311, pad: 0,
            open_token: "<bos>".into(), close_token: "<eos>".into() }),
    ];
    for (name, tokenizer, expected) in rows {
        assert_eq!(PromptTokens::read(&tokenizer).unwrap(), expected, "{name}");
    }
}

#[test]
fn metaspace_prompt_ids_equal_the_hf_reference() {
    let v = vector("gliclass_metaspace_prompt_ids_v1.json");
    assert_eq!(v["tokenizer"], "gliclass_metaspace_tokenizer_v1.json");
    let tok = metaspace_tokenizer();
    let cases = v["cases"].as_array().unwrap();
    assert!(!cases.is_empty());
    for case in cases {
        let (ids, _) = prompt_ids(&tok, &strings(&case["labels"]), case["text"].as_str().unwrap()).unwrap();
        assert_eq!(ids, u32s(&case["ids"]), "{}", case["name"]);
    }
}
