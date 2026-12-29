use std::fs;
use std::path::Path;
use std::process::Command;

use fact_extraction_kit_providers::OnnxTinyPackage;
use model_runtime_kit::{raw_digest, InstalledModelPackage, PinnedFile, INSTALLED_PACKAGE_FILE};
use tempfile::TempDir;

const TINY_PACKAGE_ID: &str = "d71b9df2da13eed3d226e53778500a9ffe9b650221e7f297a7bda75f4b025f80";
const NO_ONNX_RUNTIME: &str = "no ONNX Runtime library: set ort_library or ORT_DYLIB_PATH";

fn tiny_package(directory: &Path) -> String {
    let tokenizer = fs::read(Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../packages/kits/FactExtractionKit/Tests/Conformance/gliclass_metaspace_tokenizer_v1.json"))
        .unwrap();
    let files = OnnxTinyPackage::FILE_NAMES.iter().map(|&name| {
        let bytes = match name {
            "tokenizer.json" => tokenizer.clone(),
            "export-receipt.json" => br#"{"schema_version":1,"prefill_tokens":1024,"measured_peak_bytes":1000000}"#.to_vec(),
            graph => graph.as_bytes().to_vec(),
        };
        fs::write(directory.join(name), &bytes).unwrap();
        PinnedFile { path: name.into(), sha256: raw_digest(&bytes), bytes: i64::try_from(bytes.len()).unwrap() }
    }).collect();
    let digest = "011475814727ce7c9425b7dac323a379ab98464774d9a9c814e75adcc21c0f1c";
    let record = InstalledModelPackage::new("nuextract-tiny", "extractor", "onnx", digest,
        &format!("numind/NuExtract-tiny-v1.5@{digest}"), files).unwrap();
    fs::write(directory.join(INSTALLED_PACKAGE_FILE), record.to_bytes()).unwrap();
    OnnxTinyPackage::descriptor(directory, &record.weights_id).unwrap().package_id
}


#[test]
fn mootai_compile() {
    let mut failures = Vec::new();
    for (scenario, units) in [
        ("cpu", vec!["cpu"]),
        ("default", vec!["neural-engine", "gpu", "cpu"]),
        ("extractor", vec!["neural-engine", "gpu", "cpu"]),
        ("invalid", vec![]),
    ] {
        let scratch = TempDir::new().expect("create scratch directory");
        let directory = scratch.path().join("package");
        let home = scratch.path().join("home");
        fs::create_dir_all(&directory).unwrap();
        fs::create_dir_all(&home).unwrap();
        if scenario == "extractor" {
            let package_id = tiny_package(&directory);
            if package_id != TINY_PACKAGE_ID {
                failures.push(format!("{scenario}: descriptor package id {package_id}"));
            }
        }
        let mut command = Command::new(env!("CARGO_BIN_EXE_mootai"));
        command.arg("compile")
            .env("HOME", &home).env("XDG_DATA_HOME", home.join("data"))
            .env("LOCALAPPDATA", home.join("AppData/Local")).env("USERPROFILE", &home)
            .env_remove("ORT_DYLIB_PATH");
        match scenario {
            "cpu" => { command.arg(&directory).args(["--unit", "cpu"]); }
            "default" | "extractor" => { command.arg(&directory); }
            _ => { command.args(["--unit", "tpu"]).arg(&directory); }
        }
        let output = command.output().expect("run mootai");
        if scenario == "invalid" {
            if output.status.success() {
                failures.push(format!("{scenario}: expected a usage error"));
            }
            continue;
        }
        let stdout = String::from_utf8(output.stdout).expect("stdout is UTF-8");
        let lines: Vec<_> = stdout.lines().collect();
        if !output.status.success() || lines.len() != units.len() {
            failures.push(format!("{scenario}: status {}, stdout {stdout:?}", output.status));
        }
        for (line, unit) in lines.iter().zip(units) {
            let holds = if scenario == "extractor" {
                *line == format!("{TINY_PACKAGE_ID} on {unit}: failed, {NO_ONNX_RUNTIME}")
            } else {
                let prefix = format!("package on {unit}: failed, ");
                line.starts_with(&prefix) && line.len() > prefix.len()
            };
            if !holds {
                failures.push(format!("{scenario}: unexpected unit line {line:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
