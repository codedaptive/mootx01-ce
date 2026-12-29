use std::path::Path;

use moot_product_identity::settings::SettingValue;

use super::Package;

const COL_SMALL_ID: &str = "llmlingua2-mbert-v1";

pub(crate) fn recall_compression_values(package: &Package, package_dir: &Path) -> Vec<(String, SettingValue)> {
    if package.id != COL_SMALL_ID { return Vec::new(); }
    let pinned = |matches: &dyn Fn(&str) -> bool| {
        package.pins.iter().find(|pin| matches(&pin.path)).map(|pin| package_dir.join(&pin.path).display().to_string())
    };
    let mut values = vec![
        ("enabled".to_owned(), SettingValue::Bool(true)),
        ("model".to_owned(), SettingValue::from("mbert")),
        ("version".to_owned(), SettingValue::String(package.release_tag.clone())),
    ];
    if package.platform == "apple" { values.push(("precision".to_owned(), SettingValue::from("fp16"))); }
    let pinned_keys = [
        ("coreai_asset", pinned(&|path| path.ends_with(".aimodel"))),
        ("onnx_model", pinned(&|path| path.ends_with(".onnx"))),
        ("tokenizer_json", pinned(&|path| path == "tokenizer.json")),
        ("budget_tokenizer", pinned(&|path| path == "cl100k_base.tiktoken")),
    ];
    values.extend(pinned_keys.into_iter().filter_map(|(key, value)| value.map(|value| (key.to_owned(), SettingValue::String(value)))));
    values
}
