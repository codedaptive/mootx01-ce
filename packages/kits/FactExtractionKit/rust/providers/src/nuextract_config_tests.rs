// codechi:test rit
use super::NuExtractWorkerConfig;
use fact_extraction_kit::FactExtractionError;

#[test]
fn validate_engine_requires_the_package_directory_its_four_onnx_files_and_the_tokenizer() {
    let rows: [(&str, Option<&str>, bool, Result<(), &str>); 5] = [
        ("complete", None, false, Ok(())),
        ("missing prefill graph", Some("prefill_b.onnx"), false, Err("unavailable")),
        ("missing decode data", Some("decode_b.onnx.data"), false, Err("unavailable")),
        ("missing tokenizer", Some("tokenizer.json"), false, Err("unavailable")),
        ("package is a file", None, true, Err("not a directory")),
    ];
    for (case, missing, package_is_file, expected) in rows {
        let dir = tempfile::tempdir().unwrap();
        let package = dir.path().join("tiny");
        std::fs::create_dir(&package).unwrap();
        for name in ["prefill_b.onnx", "prefill_b.onnx.data", "decode_b.onnx", "decode_b.onnx.data", "tokenizer.json"] {
            if missing != Some(name) {
                std::fs::write(package.join(name), b"x").unwrap();
            }
        }
        let onnx_asset = if package_is_file { package.join("tokenizer.json") } else { package.clone() };
        let config = NuExtractWorkerConfig::tiny_v1_5(onnx_asset, package.join("tokenizer.json"), "v", 8);
        match (config.validate_engine(), expected) {
            (Ok(()), Ok(())) => {}
            (Err(FactExtractionError::Unavailable(message)), Err(fragment)) =>
                assert!(message.contains(fragment), "{case}: {message}"),
            (result, expected) => panic!("{case}: {result:?}, expected {expected:?}"),
        }
    }
}
