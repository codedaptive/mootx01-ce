//! The helper `native_package_judge_tests` and `installed_package_tests` share.

use std::path::{Path,PathBuf};
use serde_json::json;
use sha2::{Digest,Sha256};

#[cfg(feature="arctic-selector")]
pub(super) fn cross_encoder_judge_package(root:&Path,name:&str,template_sha256:&str,runtime:&str,peak:Option<i64>)->PathBuf {
    let dir=root.join(name);
    std::fs::create_dir_all(&dir).unwrap();
    let mut pins=serde_json::Map::new();
    let receipt_bytes=peak.map(|peak|format!(r#"{{"schema_version":1,"measured_peak_bytes":{peak}}}"#)).unwrap_or_default();
    let tokenizer=serde_json::to_vec(&minimal_tokenizer()).unwrap();
    let files:Vec<(&str,&[u8])>=[("model.onnx",&b"onnx"[..]),("tokenizer.json",&tokenizer[..])]
        .into_iter().chain(peak.map(|_|("export-receipt.json",receipt_bytes.as_bytes()))).collect();
    for (file,bytes) in files {
        std::fs::write(dir.join(file),bytes).unwrap();
        pins.insert(file.into(),json!(format!("{:x}",Sha256::digest(bytes))));
    }
    let manifest=json!({"schema_version":2,"architecture":"cross-encoder-judge-v1","runtime":runtime,
        "prompt_format":"cross-encoder-nli-chunkmax-v2","template_sha256":template_sha256,
        "files":{"model":"model.onnx","tokenizer":"tokenizer.json"},
        "max_tokens":512,"files_sha256":pins});
    std::fs::write(dir.join("judge_manifest.json"),serde_json::to_vec(&manifest).unwrap()).unwrap();
    dir
}

#[cfg(feature="arctic-selector")]
fn minimal_tokenizer()->serde_json::Value {
    let special=|id:u32,content:&str|json!({"id":id,"content":content,"single_word":false,"lstrip":false,
        "rstrip":false,"normalized":false,"special":true});
    let metaspace=json!({"type":"Metaspace","replacement":"\u{2581}","prepend_scheme":"always","split":true});
    json!({
        "version":"1.0","truncation":null,"padding":null,
        "added_tokens":[special(0,"[PAD]"),special(1,"[CLS]"),special(2,"[SEP]"),special(3,"[UNK]")],
        "normalizer":{"type":"Sequence","normalizers":[
            {"type":"Replace","pattern":{"Regex":"\\s{2,}|[\\n\\r\\t]"},"content":" "},
            {"type":"NFC"},
            {"type":"Strip","strip_left":false,"strip_right":true}]},
        "pre_tokenizer":metaspace.clone(),
        "post_processor":{
            "type":"TemplateProcessing",
            "single":[
                {"SpecialToken":{"id":"[CLS]","type_id":0}},
                {"Sequence":{"id":"A","type_id":0}},
                {"SpecialToken":{"id":"[SEP]","type_id":0}}],
            "pair":[
                {"SpecialToken":{"id":"[CLS]","type_id":0}},
                {"Sequence":{"id":"A","type_id":0}},
                {"SpecialToken":{"id":"[SEP]","type_id":0}},
                {"Sequence":{"id":"B","type_id":1}},
                {"SpecialToken":{"id":"[SEP]","type_id":0}}],
            "special_tokens":{
                "[CLS]":{"id":"[CLS]","ids":[1],"tokens":["[CLS]"]},
                "[SEP]":{"id":"[SEP]","ids":[2],"tokens":["[SEP]"]}}},
        "decoder":metaspace,
        "model":{"type":"Unigram","unk_id":3,"byte_fallback":false,
            "vocab":[["[PAD]",0.0],["[CLS]",0.0],["[SEP]",0.0],["[UNK]",0.0],["\u{2581}a",-1.0]]}
    })
}
