// codechi:test rit
use super::graph_prefill_tokens::graph_prefill_tokens;
use super::*;
use crate::test_support::onnx_protobuf::{delimited, integer};
use model_runtime_kit::WalkFailure;
use std::path::Path;

#[test]
fn charge_logging_logs_one_line_when_the_peak_is_below_installed() {
    let below = "FactExtractionKit: Tiny export receipt measured_peak_bytes 1 is below installed 10; charging installed";
    let rows: [(&str, Option<i64>, i64, Vec<&str>); 4] = [
        ("below", Some(1), 10, vec![below]),
        ("equal", Some(10), 10, vec![]),
        ("above", Some(11), 10, vec![]),
        ("missing", None, 10, vec![]),
    ];
    for (case, measured, installed, lines) in rows {
        let mut logged: Vec<String> = Vec::new();
        crate::charge_logging::charge_logging(measured, installed, super::charged_peak_bytes::CHARGE_LABEL,
            |line| logged.push(line.to_string()));
        assert_eq!(logged, lines, "{case}");
    }
}

const WEIGHTS_ID: &str = "numind/NuExtract-tiny-v1.5@011475814727ce7c9425b7dac323a379ab98464774d9a9c814e75adcc21c0f1c";
const RECEIPT: &str = r#"{"schema_version":1,"prefill_tokens":1024,"measured_peak_bytes":4096}"#;
const TOKENIZER_SHA256: &str = "44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a";

fn package(directory: &Path, receipt: &str, missing: Option<&str>) {
    for (name, bytes) in [("prefill_b.onnx", "prefill"), ("prefill_b.onnx.data", "pdata"), ("decode_b.onnx", "decode"),
        ("decode_b.onnx.data", "ddata"), ("tokenizer.json", "{}"), ("export-receipt.json", receipt)] {
        if missing != Some(name) {
            std::fs::write(directory.join(name), bytes).unwrap();
        }
    }
}

#[cfg(unix)]
fn symlink_receipt(dir: &Path) {
    std::fs::rename(dir.join("export-receipt.json"), dir.join("receipt-target.json")).unwrap();
    std::os::unix::fs::symlink(dir.join("receipt-target.json"), dir.join("export-receipt.json")).unwrap();
}

#[cfg(unix)]
fn unreadable_receipt(dir: &Path) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(dir.join("export-receipt.json"), std::fs::Permissions::from_mode(0o000)).unwrap();
}

#[cfg(unix)]
fn directory_receipt(dir: &Path) {
    std::fs::remove_file(dir.join("export-receipt.json")).unwrap();
    std::fs::create_dir(dir.join("export-receipt.json")).unwrap();
}

#[cfg(unix)]
fn fifo_receipt(dir: &Path) {
    std::fs::remove_file(dir.join("export-receipt.json")).unwrap();
    let path = std::ffi::CString::new(dir.join("export-receipt.json").into_os_string().into_encoded_bytes()).unwrap();
    assert_eq!(unsafe { libc::mkfifo(path.as_ptr(), 0o644) }, 0);
}

#[test]
fn descriptor_builds_the_package_or_refuses_it() {
    let with_weights_id = format!(
        r#"{{"schema_version":1,"weights_id":"{WEIGHTS_ID}","prefill_tokens":1024,"measured_peak_bytes":4096}}"#);
    let lab_only = format!(r#"{{"schema_version":1,"weights_id":"{WEIGHTS_ID}","prefill_tokens":1024,"lab_only":"cpu parity"}}"#);
    let oversized = " ".repeat(usize::try_from(model_runtime_kit::export_receipt::MAXIMUM_BYTES).unwrap() + 1);
    let unchanged: fn(&Path) = |_| {};
    type Row<'a> = (&'a str, &'a str, Option<&'a str>, fn(&Path), Result<(&'a str, usize, i64, i64), RuntimeFailure>);
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut rows: Vec<Row> = vec![
        ("complete", RECEIPT, None, unchanged, Ok(("model-v1", 6, 94, 4096))),
        ("weights id", &with_weights_id, None, unchanged, Ok((WEIGHTS_ID, 6, 201, 4096))),
        ("missing prefill graph", RECEIPT, Some("prefill_b.onnx"), unchanged, Err(RuntimeFailure::AssetMismatch)),
        ("missing decode data", RECEIPT, Some("decode_b.onnx.data"), unchanged, Err(RuntimeFailure::AssetMismatch)),
        ("missing tokenizer", RECEIPT, Some("tokenizer.json"), unchanged, Err(RuntimeFailure::AssetMismatch)),
        ("no receipt file", RECEIPT, Some("export-receipt.json"), unchanged, Ok(("model-v1", 5, 25, 25))),
        ("no peak", r#"{"schema_version":1,"prefill_tokens":1024}"#, None, unchanged, Ok(("model-v1", 6, 67, 67))),
        ("lab only", &lab_only, None, unchanged, Ok((WEIGHTS_ID, 6, 198, 198))),
        ("corrupt receipt", "not json", None, unchanged, Ok(("model-v1", 6, 33, 33))),
        ("oversized receipt", &oversized, None, unchanged, Err(RuntimeFailure::UnsupportedPackage)),
        ("peak below installed", r#"{"schema_version":1,"prefill_tokens":1024,"measured_peak_bytes":90}"#, None, unchanged,
            Ok(("model-v1", 6, 92, 92))),
    ];
    #[cfg(unix)]
    rows.extend::<[Row; 4]>([
        ("symlinked receipt", RECEIPT, None, symlink_receipt, Err(RuntimeFailure::UnsupportedPackage)),
        ("unreadable receipt", RECEIPT, None, unreadable_receipt, Ok(("model-v1", 5, 25, 25))),
        ("directory receipt", RECEIPT, None, directory_receipt, Err(RuntimeFailure::UnsupportedPackage)),
        ("fifo receipt", RECEIPT, None, fifo_receipt, Err(RuntimeFailure::UnsupportedPackage)),
    ]);
    for (case, receipt, missing, edit, expected) in rows {
        let dir = tempfile::tempdir().unwrap();
        package(dir.path(), receipt, missing);
        edit(dir.path());
        let built = OnnxTinyPackage::descriptor(dir.path(), "model-v1");
        match expected {
            Ok((revision, listed, installed, peak)) => {
                let d = built.unwrap_or_else(|error| panic!("{case}: {error:?}"));
                assert_eq!((d.architecture.as_str(), d.backend_abi.as_str()), ("nuextract-onnx-tiny", "nuextract-onnx-v1"), "{case}");
                let names = ["prefill_b.onnx", "prefill_b.onnx.data", "decode_b.onnx", "decode_b.onnx.data", "tokenizer.json",
                    "export-receipt.json"];
                assert_eq!(d.assets.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(), &names[..listed], "{case}");
                assert_eq!((d.checkpoint_revision.as_str(), d.installed_bytes, d.estimated_peak_bytes), (revision, installed, peak), "{case}");
                assert_eq!(d.tokenizer_hash, TOKENIZER_SHA256, "{case}");
            }
            Err(failure) => assert_eq!(built.err(), Some(failure), "{case}"),
        }
    }
}

#[test]
fn validate_accepts_the_onnx_tiny_package_only() {
    let dir = tempfile::tempdir().unwrap();
    package(dir.path(), RECEIPT, None);
    let built = OnnxTinyPackage::descriptor(dir.path(), "model-v1").unwrap();
    let mut other_architecture = built.clone();
    other_architecture.architecture = "nuextract-candle-tiny".into();
    let mut other_abi = built.clone();
    other_abi.backend_abi = "nuextract-worker-v3".into();
    let without_receipt = tempfile::tempdir().unwrap();
    package(without_receipt.path(), RECEIPT, Some("export-receipt.json"));
    let built_without_receipt = OnnxTinyPackage::descriptor(without_receipt.path(), "model-v1").unwrap();
    let mut missing_asset = built.clone();
    missing_asset.assets.retain(|asset| asset.name != "decode_b.onnx.data");
    for (case, descriptor, expected) in [
        ("built", built, Ok(())),
        ("built without a receipt", built_without_receipt, Ok(())),
        ("other architecture", other_architecture, Err(RuntimeFailure::UnsupportedPackage)),
        ("other backend abi", other_abi, Err(RuntimeFailure::UnsupportedPackage)),
        ("missing asset", missing_asset, Err(RuntimeFailure::AssetMismatch)),
    ] {
        assert_eq!(OnnxTinyPackage::validate(&descriptor), expected, "{case}");
    }
}

#[test]
fn tiny_backend_refuses_an_other_package_or_a_changed_receipt() {
    let rows = [
        ("other architecture", Some("nuextract-candle-tiny"), None, WalkFailure::Failed(RuntimeFailure::UnsupportedPackage)),
        ("receipt changed after the descriptor", None,
            Some(r#"{"schema_version":1,"prefill_tokens":512,"measured_peak_bytes":4096}"#),
            WalkFailure::Failed(RuntimeFailure::AssetMismatch)),
    ];
    for (case, architecture, receipt, expected) in rows {
        let dir = tempfile::tempdir().unwrap();
        package(dir.path(), RECEIPT, None);
        let mut descriptor = OnnxTinyPackage::descriptor(dir.path(), "model-v1").unwrap();
        if let Some(architecture) = architecture {
            descriptor.architecture = architecture.into();
        }
        if let Some(receipt) = receipt {
            std::fs::write(dir.path().join("export-receipt.json"), receipt).unwrap();
        }
        assert_eq!(OnnxTinyPackage::tiny_backend(&descriptor, None).err(), Some(expected), "{case}");
    }
    #[cfg(unix)]
    {
        let dir = tempfile::tempdir().unwrap();
        package(dir.path(), RECEIPT, None);
        let descriptor = OnnxTinyPackage::descriptor(dir.path(), "model-v1").unwrap();
        symlink_receipt(dir.path());
        assert_eq!(OnnxTinyPackage::tiny_backend(&descriptor, None).err(),
            Some(WalkFailure::Failed(RuntimeFailure::UnsupportedPackage)), "receipt symlinked after the descriptor");
    }
}

#[test]
fn graph_file_names_are_the_two_graphs_and_their_weights() {
    let rows: [(&str, &[&str]); 1] = [
        ("E-v1 package", &["prefill_b.onnx", "prefill_b.onnx.data", "decode_b.onnx", "decode_b.onnx.data"]),
    ];
    for (name, expected) in rows {
        assert_eq!(OnnxTinyPackage::graph_file_names(), expected, "{name}");
    }
}

fn prefill_graph(dimensions: &[Option<u64>]) -> Vec<u8> {
    let shape: Vec<u8> = dimensions.iter().flat_map(|dimension| {
        delimited(1, &dimension.map_or_else(|| delimited(2, b"P"), |n| integer(1, n)))
    }).collect();
    let tensor = [integer(1, 7), delimited(2, &shape)].concat();
    let input = [delimited(1, b"input_ids"), delimited(2, &delimited(1, &tensor))].concat();
    let mask = [delimited(1, b"attention_mask"), delimited(2, &delimited(1, &tensor))].concat();
    let graph = [delimited(2, b"prefill"), delimited(11, &mask), delimited(11, &input)].concat();
    [integer(1, 8), delimited(7, &graph)].concat()
}

#[test]
fn graph_prefill_tokens_reads_a_fixed_input_ids_width() {
    let rows: [(&str, Vec<u8>, Option<usize>); 6] = [
        ("fixed [1, 768]", prefill_graph(&[Some(1), Some(768)]), Some(768)),
        ("dynamic width", prefill_graph(&[Some(1), None]), None),
        ("zero width", prefill_graph(&[Some(1), Some(0)]), None),
        ("batch of two", prefill_graph(&[Some(2), Some(768)]), None),
        ("rank three", prefill_graph(&[Some(1), Some(768), Some(1)]), None),
        ("not a graph", b"prefill".to_vec(), None),
    ];
    for (case, graph, expected) in rows {
        assert_eq!(graph_prefill_tokens(&graph), expected, "{case}");
    }
}

#[test]
fn worker_config_takes_the_prefill_from_the_receipt_or_the_graph() {
    let fixed = prefill_graph(&[Some(1), Some(768)]);
    let dynamic = prefill_graph(&[Some(1), None]);
    let rows: [(&str, Option<&str>, &[u8], usize); 5] = [
        ("receipt prefill 512", Some(r#"{"schema_version":1,"prefill_tokens":512}"#), &fixed, 512),
        ("corrupt receipt, graph P 768", Some("not json"), &fixed, 768),
        ("receipt without prefill, graph P 768", Some(r#"{"schema_version":1}"#), &fixed, 768),
        ("no receipt file, graph P 768", None, &fixed, 768),
        ("no receipt file, no fixed P", None, &dynamic, 1024),
    ];
    for (case, receipt, graph, expected) in rows {
        let dir = tempfile::tempdir().unwrap();
        package(dir.path(), receipt.unwrap_or_default(), receipt.is_none().then_some("export-receipt.json"));
        std::fs::write(dir.path().join("prefill_b.onnx"), graph).unwrap();
        let descriptor = OnnxTinyPackage::descriptor(dir.path(), "model-v1").unwrap_or_else(|error| panic!("{case}: {error:?}"));
        let config = OnnxTinyPackage::worker_config(&descriptor).unwrap_or_else(|error| panic!("{case}: {error:?}"));
        assert_eq!((config.prefill_tokens, config.onnx_asset.as_path()), (expected, dir.path()), "{case}");
    }
    #[cfg(unix)]
    for (case, edit) in [("receipt unreadable after the descriptor", unreadable_receipt as fn(&Path)),
        ("receipt removed after the descriptor", |dir: &Path| std::fs::remove_file(dir.join("export-receipt.json")).unwrap())] {
        let dir = tempfile::tempdir().unwrap();
        package(dir.path(), r#"{"schema_version":1,"prefill_tokens":512}"#, None);
        std::fs::write(dir.path().join("prefill_b.onnx"), &fixed).unwrap();
        let descriptor = OnnxTinyPackage::descriptor(dir.path(), "model-v1").unwrap();
        edit(dir.path());
        let config = OnnxTinyPackage::worker_config(&descriptor).unwrap_or_else(|error| panic!("{case}: {error:?}"));
        assert_eq!(config.prefill_tokens, 768, "{case}");
    }
}

#[test]
fn charged_peak_bytes_is_the_larger_of_the_peak_and_installed() {
    let rows: [(Option<i64>, i64, i64); 6] = [
        (Some(4096), 94, 4096),
        (Some(90), 94, 94),
        (Some(10), 10, 10),
        (Some(11), 10, 11),
        (None, 94, 94),
        (None, 10_000_000_000, 10_000_000_000),
    ];
    for (measured, installed, expected) in rows {
        assert_eq!(OnnxTinyPackage::charged_peak_bytes(measured, installed), expected, "{measured:?} {installed}");
    }
}
