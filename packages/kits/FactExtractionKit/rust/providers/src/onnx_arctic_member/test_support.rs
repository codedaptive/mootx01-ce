use serde_json::{json, Value};

pub(super) const VOCAB: &str = "[PAD]\n[UNK]\n[CLS]\n[SEP]\nhello\nworld\n##s\n";

pub(super) const WORD_PIECE_JSON: &str = concat!(
    r#"{"version":"1.0","truncation":null,"padding":null,"added_tokens":[],"normalizer":null,"#,
    r#""pre_tokenizer":null,"post_processor":null,"decoder":null,"model":{"type":"WordPiece","unk_token":"[UNK]","#,
    r###""continuing_subword_prefix":"##","max_input_chars_per_word":100,"vocab":{"[UNK]":0,"<pad>":1}}}"###
);

pub(super) fn arctic_manifest() -> Value {
    let float16 = |name: &str| json!({"name": name, "dtype": "Float16"});
    json!({
        "schema_version": 1, "architecture": "arctic-finder-member-v1", "head_hidden_size": 1, "temperature": 1.0,
        "heads": {"categories": {"kind": "multilabel", "labels": ["age", "birthday"]}},
        "inputs": [float16("input_high"), float16("input_mid"), float16("input_low"), float16("attention_mask")],
        "id_split": {"base": 64, "inputs": ["input_high", "input_mid", "input_low"], "dtype": "Float16"},
        "output": {"name": "logits", "width": 2, "heads": [{"name": "categories", "width": 2, "columns": [0, 2]}]}})
}

pub(super) fn pinned_xlm_r_asset() -> String {
    let added = [("<s>", 0), ("<pad>", 1), ("</s>", 2), ("<unk>", 3), ("<mask>", 250_001)].map(|(piece, id)| {
        format!(r#"{{"id":{id},"content":"{piece}","single_word":false,"lstrip":{},"rstrip":false,"normalized":false,"special":true}}"#, id == 250_001)
    });
    let real = [("<s>", "0.0"), ("<pad>", "0.0"), ("</s>", "0.0"), ("<unk>", "0.0"), ("▁a", "-1.0"), ("▁b", "-2.0"), ("b", "-3.0")];
    let entries: Vec<String> = real.iter().map(|(piece, score)| format!(r#"["{piece}",{score}]"#))
        .chain((7..250_001).map(|n| format!(r#"["一{n}",-10.0]"#)))
        .chain([r#"["<mask>",0.0]"#.to_owned()]).collect();
    format!(concat!(
        r#"{{"truncation":null,"padding":null,"added_tokens":[{}],"#,
        r#""normalizer":{{"type":"Precompiled","precompiled_charsmap":"AAQAAAAA{}"}},"#,
        r#""pre_tokenizer":{{"type":"Sequence","pretokenizers":[{{"type":"WhitespaceSplit"}},"#,
        r#"{{"type":"Metaspace","replacement":"▁","prepend_scheme":"always","split":true}}]}},"#,
        r#""post_processor":{{"type":"TemplateProcessing","single":[{{"SpecialToken":{{"id":"<s>","type_id":0}}}},"#,
        r#"{{"Sequence":{{"id":"A","type_id":0}}}},{{"SpecialToken":{{"id":"</s>","type_id":0}}}}],"#,
        r#""pair":[{{"Sequence":{{"id":"A","type_id":0}}}}],"special_tokens":{{"<s>":{{"id":"<s>","ids":[0],"tokens":["<s>"]}},"#,
        r#""</s>":{{"id":"</s>","ids":[2],"tokens":["</s>"]}}}}}},"#,
        r#""model":{{"type":"Unigram","unk_id":3,"byte_fallback":false,"vocab":[{}]}}}}"#),
        added.join(","), "A".repeat(1364), entries.join(","))
}
