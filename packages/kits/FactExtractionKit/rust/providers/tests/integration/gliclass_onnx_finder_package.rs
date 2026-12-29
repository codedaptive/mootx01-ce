use crate::gliclass_onnx_package_fixture::package;
use fact_extraction_kit_providers::fact_finders::FactFinderPackage;

#[test]
fn gliclass_onnx_finder_package() {
    let Some(paths) = std::env::var_os("MOOT_GLICLASS_ONNX_MEMBERS").filter(|v| !v.is_empty()) else {
        println!("skip gliclass-onnx-package: MOOT_GLICLASS_ONNX_MEMBERS is unset or empty");
        return;
    };
    let mut failures = Vec::new();
    for directory in std::env::split_paths(&paths) {
        let (root, shape, expected, should_load) = package(&directory);
        let outcome = if should_load { "load" } else { "refused" };
        match FactFinderPackage::load(root.path(), None) {
            Ok(loaded) => {
                println!("gliclass-onnx-package {} loaded=true refusal=- expected={outcome}", directory.display());
                let actual = &loaded.finders.iter().find(|f| f.name == shape).unwrap().labels;
                if !should_load || actual != &expected {
                    failures.push(format!("{}: unexpectedly loaded or labels differ: {actual:?} != {expected:?}", directory.display()));
                }
            }
            Err(refusal) => {
                println!("gliclass-onnx-package {} loaded=false refusal={refusal} expected={outcome}", directory.display());
                if should_load || refusal != "invalid GLiClass finder member" {
                    failures.push(format!("{}: {refusal}", directory.display()));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
