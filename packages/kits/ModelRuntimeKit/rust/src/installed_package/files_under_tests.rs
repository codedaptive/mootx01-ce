use super::{InstalledModelPackage, PinnedFile};

#[test]
fn files_under_matches_exact_paths_and_sorted_descendants() {
    let pin = |path: &str, digit: &str| PinnedFile {
        path: path.into(), sha256: digit.repeat(64), bytes: 1,
    };
    let record = InstalledModelPackage::new("base", "base", "onnx", &"f".repeat(64),
        &format!("base@{}", "0".repeat(64)), vec![
            pin("model.aimodel/weights/w.bin", "a"),
            pin("model.aimodel/model.mil", "b"),
            pin("model.aimodel2/x", "c"),
            pin("graph.onnx", "d"),
            pin("base-manifest.json", "e"),
        ]).unwrap();
    for (asset, paths, digests) in [
        ("model.aimodel", vec!["model.aimodel/model.mil", "model.aimodel/weights/w.bin"],
            vec!["b".repeat(64), "a".repeat(64)]),
        ("graph.onnx", vec!["graph.onnx"], vec!["d".repeat(64)]),
    ] {
        let files = record.files_under(asset);
        assert_eq!(files.iter().map(|file| file.path.as_str()).collect::<Vec<_>>(), paths, "{asset}");
        assert_eq!(files.into_iter().map(|file| file.sha256).collect::<Vec<_>>(), digests, "{asset}");
    }
}
