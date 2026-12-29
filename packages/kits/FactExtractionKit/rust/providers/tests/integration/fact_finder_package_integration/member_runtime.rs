use fact_extraction_kit_providers::FactFinderPackage;
use serde_json::json;

use super::package;

#[test]
fn a_package_loads_each_gliclass_member_by_its_own_runtime() {
    let no_model = package(&[json!({"target": "gliclass_member_file:factoid_gliclass_plain_s42/model.onnx", "delete": true})], "gliclass-onnx");
    let no_tokenizer = package(&[], "gliclass-onnx");
    std::fs::remove_file(no_tokenizer.path().join("factoid_gliclass_plain_s43/tokenizer.json")).unwrap();
    let rows: [(&str, tempfile::TempDir, Result<[(&str, &str); 3], &str>); 4] = [
        ("onnx members with model.onnx", package(&[], "gliclass-onnx"), Ok([
            ("factoid_gliclass_plain_s42", "gliclass-onnx"),
            ("factoid_gliclass_plain_s43", "gliclass-onnx"),
            ("fact_gliclass_plain_s42", "gliclass-onnx"),
        ])),
        ("onnx member without model.onnx", no_model, Err("invalid GLiClass finder member")),
        ("onnx member without tokenizer.json", no_tokenizer, Err("invalid GLiClass finder member")),
        ("coreai members", package(&[], "gliclass-coreai"), Err("invalid GLiClass finder member")),
    ];
    for (case, dir, expected) in rows {
        let loaded = FactFinderPackage::load(dir.path(), None);
        match expected {
            Ok(runtimes) => {
                let package = loaded.unwrap_or_else(|error| panic!("{case}: {error}"));
                let mut seeds: Vec<(String, String)> = package
                    .finders
                    .iter()
                    .flat_map(|finder| &finder.variants)
                    .flat_map(|variant| &variant.seeds)
                    .filter_map(|seed| seed.gliclass.as_ref().map(|member| (seed.name.clone(), member.runtime.clone())))
                    .collect();
                seeds.sort();
                let mut expected: Vec<(String, String)> =
                    runtimes.iter().map(|(name, runtime)| (name.to_string(), runtime.to_string())).collect();
                expected.sort();
                assert_eq!(seeds, expected, "{case}");
            }
            Err(reason) => assert_eq!(loaded.err().as_deref(), Some(reason), "{case}"),
        }
    }
}
