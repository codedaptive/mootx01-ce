// codechi:test rit
//! commands/required_models/tests/list.rs — the required-model list: the packages it names and
//! the parser's refusal of escaping, backslash and drive paths.

use std::path::Path;

use moot_product_identity::settings::SettingValue;

use crate::commands::required_models::{asset_url, packages, parse, recall_compression_values, Package, Pin, RequiredEncoder, THIS_PLATFORM};

#[test]
fn required_set_names_the_span_encoder_and_the_onnx_packages() {
    let apple = packages("apple").unwrap();
    let apple_ids: Vec<&str> = apple.iter().map(|p| p.id.as_str()).collect();
    assert_eq!(apple_ids, vec!["arctic-embed-s-w60", "gliclass-instruct-edge-v1", "llmlingua2-mbert-v1",
        "ms-marco-minilm-l6-cross-v1"]);
    assert!(apple[0].pins.contains(&Pin { path: "ArcticEmbedS-embed.aimodel".into(),
        sha256: "85553b9aefd99be043db336ba2941b389ee4a2387e6d7fbca2fa6033f42f099b".into(), is_directory: true }));
    let linux = packages(THIS_PLATFORM).unwrap();
    let linux_ids: Vec<&str> = linux.iter().map(|p| p.id.as_str()).collect();
    assert_eq!(linux_ids, vec!["arctic-embed-s-w60", "gliclass-instruct-edge-v1", "llmlingua2-mbert-v1",
        "minilm-l6-v2-w60", "ms-marco-minilm-l6-cross-v1"]);
    assert!(linux[0].pins.contains(&Pin { path: "ArcticEmbedS".into(),
        sha256: "31e0ca8f9cefec4639d1d58e9007d84193032cf0dce266c223bd8a927bd687be".into(), is_directory: true }));
    assert!(linux[3].pins.contains(&Pin { path: "MiniLM-L6-v2".into(),
        sha256: "b808028465db4b0caf6820d3c2f52ff4ec6be42734e07d5ce8921c443c9e7ea7".into(), is_directory: true }));
    assert!(linux[4].pins.contains(&Pin { path: "MsMarcoMinilmL6CrossV1".into(),
        sha256: "d2315fc5201c2c82dd39125d648c3b151afd95339ceddc105198311f67b8183a".into(), is_directory: true }));
    assert!(linux.iter().all(|p| p.pins.iter().all(|pin| pin.path != "model.safetensors")));
    assert_eq!(asset_url(&linux[0], "codedaptive/mootx01-ce"),
        "https://github.com/codedaptive/mootx01-ce/releases/download/models-arctic-embed-s-w60-v2/arctic-embed-s-w60-onnx-31e0ca8f.tar.gz");
    assert_eq!(asset_url(&linux[3], "codedaptive/mootx01-ce"),
        "https://github.com/codedaptive/mootx01-ce/releases/download/models-minilm-l6-v2-w60/minilm-l6-v2-w60-onnx.tar.gz");
    assert_eq!(asset_url(&linux[4], "codedaptive/mootx01-ce"),
        "https://github.com/codedaptive/mootx01-ce/releases/download/models-ms-marco-minilm-l6-cross-v1/ms-marco-minilm-l6-cross-v1-onnx.tar.gz");
}

#[test]
fn list_parser_refuses_an_escaping_backslash_or_drive_path() {
    let sha = "a".repeat(64);
    for (id, pin) in [("../x", "v"), ("ok", "../v"), ("ok", "a\\b"), ("ok", "C:v"), ("a\\b", "v")] {
        assert!(parse(&format!("{id}\tlinux\tt\ta\t{sha}\t{pin}={sha}\n")).is_err(), "{id} {pin}");
    }
    assert_eq!(parse(&format!("ok\tlinux\tt\ta\t{sha}\tdir/v={sha}\n")).unwrap().len(), 1);
}

const SHA: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const TAG: &str = "models-llmlingua2-mbert-v1";
pub(super) const PACKAGE_DIR: &str = "/m/llmlingua2-mbert-v1";

fn package(id: &str, platform: &str, pins: &[(&str, bool)]) -> Package {
    Package {
        id: id.into(), platform: platform.into(), release_tag: TAG.into(), asset: format!("{id}.tar.gz"), sha256: SHA.into(),
        pins: pins.iter().map(|(path, is_directory)| Pin { path: (*path).into(), sha256: SHA.into(), is_directory: *is_directory }).collect(),
    }
}

pub(super) fn apple() -> Package {
    package("llmlingua2-mbert-v1", "apple", &[("model.aimodel", true), ("tokenizer.json", false), ("cl100k_base.tiktoken", false)])
}

fn enabled_then(rows: &[(&str, &str)]) -> Vec<(String, SettingValue)> {
    let mut values = vec![("enabled".to_owned(), SettingValue::Bool(true))];
    values.extend(rows.iter().map(|(key, value)| ((*key).to_owned(), SettingValue::String((*value).to_owned()))));
    values
}

#[test]
fn recall_compression_values_cases() {
    let linux = package("llmlingua2-mbert-v1", "linux", &[
        ("COL-small-onnx-fp16-digits-r1_l512.onnx", false), ("COL-small-onnx-fp16-digits.weights", false),
        ("tokenizer.json", false), ("cl100k_base.tiktoken", false)]);
    let cases = [
        ("apple", apple(), enabled_then(&[
            ("model", "mbert"), ("version", "models-llmlingua2-mbert-v1"), ("precision", "fp16"),
            ("coreai_asset", "/m/llmlingua2-mbert-v1/model.aimodel"), ("tokenizer_json", "/m/llmlingua2-mbert-v1/tokenizer.json"),
            ("budget_tokenizer", "/m/llmlingua2-mbert-v1/cl100k_base.tiktoken")])),
        ("linux", linux, enabled_then(&[
            ("model", "mbert"), ("version", "models-llmlingua2-mbert-v1"),
            ("onnx_model", "/m/llmlingua2-mbert-v1/COL-small-onnx-fp16-digits-r1_l512.onnx"),
            ("tokenizer_json", "/m/llmlingua2-mbert-v1/tokenizer.json"),
            ("budget_tokenizer", "/m/llmlingua2-mbert-v1/cl100k_base.tiktoken")])),
        ("other id", package("arctic-embed-s-w60", "apple", &[("model.aimodel", true)]), Vec::new()),
    ];
    for (name, package, expected) in cases {
        assert_eq!(recall_compression_values(&package, Path::new(PACKAGE_DIR)), expected, "{name}");
    }
}

#[test]
fn required_encoder_of_names_the_span_encoder_and_the_pair_scorer() {
    let rows = [
        ("arctic-embed-s-w60", Some(RequiredEncoder::SpanEncoder)),
        ("ms-marco-minilm-l6-cross-v1", Some(RequiredEncoder::PairScorer)),
        ("minilm-l6-v2-w60", Some(RequiredEncoder::MiniLmSpanEncoder)),
        ("kgf-judge", None),
    ];
    for (name, expected) in rows {
        assert_eq!(RequiredEncoder::of(name), expected, "{name}");
    }
}
