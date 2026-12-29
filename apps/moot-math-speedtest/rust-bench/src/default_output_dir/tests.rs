// codechi:test zut
use super::*;

/// Against the real tree: the default folder sits in the existing tracked
/// `results/` folder (it holds README.md), and every bench source the
/// default serves exists in this crate.
#[test]
fn resolves_to_existing_results_folder() {
    let p = default_output_dir("2026-10-15", "test-hw");
    assert_eq!(p.file_name().unwrap(), "2026-10-15-test-hw");
    let parent = p.parent().expect("default dir has a parent");
    assert_eq!(parent.file_name().unwrap(), "results");
    assert!(parent.join("README.md").is_file(), "{} lacks README.md", parent.display());
    for bin in ["stress_test", "topk_bench", "ml_bench", "catalog_bench", "fdc_bench"] {
        let src = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("src/bin")
            .join(format!("{}.rs", bin));
        assert!(src.is_file(), "{} missing", src.display());
    }
}
