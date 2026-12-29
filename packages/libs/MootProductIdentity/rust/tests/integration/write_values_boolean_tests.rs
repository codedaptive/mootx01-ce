use crate::scratch_dir::{read_config, tmp_dir};
use moot_product_identity::settings;

#[test]
fn write_values_writes_a_boolean_as_json_true_beside_the_strings() {
    use settings::SettingValue;

    let dir = tmp_dir("settings-writer-typed-values");
    settings::write_values(
        &dir,
        "recall_compression",
        &[("ort_library".to_owned(), "/x/libonnxruntime.dylib".to_owned())],
    ).unwrap();
    settings::write_values(
        &dir,
        "recall_compression",
        &[
            ("enabled".to_owned(), SettingValue::Bool(true)),
            ("mode".to_owned(), SettingValue::from("fast")),
        ],
    ).unwrap();
    settings::write_values(&dir, "recall_compression", &[("off".to_owned(), false)]).unwrap();
    let root = read_config(&dir);
    assert_eq!(root["recall_compression"]["enabled"], serde_json::Value::Bool(true));
    assert_eq!(root["recall_compression"]["off"], serde_json::Value::Bool(false));
    assert_eq!(root["recall_compression"]["mode"], serde_json::Value::String("fast".to_owned()));
    assert_eq!(root["recall_compression"]["ort_library"], serde_json::Value::String("/x/libonnxruntime.dylib".to_owned()));
}
