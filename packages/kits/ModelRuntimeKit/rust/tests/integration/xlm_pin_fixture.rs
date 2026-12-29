use base64::{engine::general_purpose::STANDARD, Engine};
use std::path::PathBuf;

pub const METASPACE: &str = r#""prepend_scheme":"always","split":true"#;

pub fn charsmap_bytes(head: [u8; 4], zeros: usize, tail: &[u8]) -> Vec<u8> {
    [head.as_slice(), &vec![0; zeros], tail].concat()
}

pub fn pinned_charsmap() -> String {
    STANDARD.encode(charsmap_bytes([0, 4, 0, 0], 1025, &[]))
}

pub fn pinned_asset() -> String {
    let added = [("<s>", 0), ("<pad>", 1), ("</s>", 2), ("<unk>", 3), ("<mask>", 250_001)].map(|(piece, id)| {
        format!(r#"{{"id":{id},"content":"{piece}","single_word":false,"lstrip":{},"rstrip":false,"normalized":false,"special":true}}"#, id == 250_001)
    });
    let real = [("<s>", "0.0"), ("<pad>", "0.0"), ("</s>", "0.0"), ("<unk>", "0.0"), ("▁a", "-1.0"), ("▁b", "-2.0"), ("b", "-3.0")];
    let entries: Vec<String> = real.iter().map(|(piece, score)| format!(r#"["{piece}",{score}]"#))
        .chain((7..250_001).map(|n| format!(r#"["一{n}",-10.0]"#)))
        .chain([r#"["<mask>",0.0]"#.to_owned()]).collect();
    format!(concat!(
        r#"{{"truncation":null,"padding":null,"added_tokens":[{}],"#,
        r#""normalizer":{{"type":"Precompiled","precompiled_charsmap":"{}"}},"#,
        r#""pre_tokenizer":{{"type":"Sequence","pretokenizers":[{{"type":"WhitespaceSplit"}},"#,
        r#"{{"type":"Metaspace","replacement":"▁",{}}}]}},"#,
        r#""post_processor":{{"type":"TemplateProcessing","single":[{{"SpecialToken":{{"id":"<s>","type_id":0}}}},"#,
        r#"{{"Sequence":{{"id":"A","type_id":0}}}},{{"SpecialToken":{{"id":"</s>","type_id":0}}}}],"#,
        r#""pair":[{{"SpecialToken":{{"id":"<s>","type_id":1}}}},{{"Sequence":{{"id":"A","type_id":1}}}},"#,
        r#"{{"SpecialToken":{{"id":"</s>","type_id":1}}}},{{"SpecialToken":{{"id":"</s>","type_id":1}}}},"#,
        r#"{{"Sequence":{{"id":"B","type_id":1}}}},{{"SpecialToken":{{"id":"</s>","type_id":1}}}}],"#,
        r#""special_tokens":{{"<s>":{{"id":"<s>","ids":[0],"tokens":["<s>"]}},"#,
        r#""</s>":{{"id":"</s>","ids":[2],"tokens":["</s>"]}}}}}},"#,
        r#""model":{{"type":"Unigram","unk_id":3,"byte_fallback":false,"vocab":[{}]}}}}"#),
        added.join(","), pinned_charsmap(), METASPACE, entries.join(","))
}

pub fn replacing_once(base: &str, find: &str, replace: &str) -> Result<String, String> {
    match base.matches(find).count() {
        1 => Ok(base.replacen(find, replace, 1)),
        n => Err(format!("find occurs {n} times: {find}")),
    }
}

pub fn write_fixture(name: &str, contents: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("xlmr-pin-{}-{name}.json", std::process::id()));
    std::fs::write(&path, contents).unwrap();
    path
}
