use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};

use model_runtime_kit::PinnedFile;
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::commands::models::{installer, ManifestEntry, ModelPackageInstaller, ModelsManifest};
use crate::test_support::ScratchDir;

/// One test's scratch directory: `canonical` is the same directory in
/// canonical form (the tests compare canonical paths), and `_scratch`
/// removes the tree on drop, on a pass and on a panic.
pub(super) struct Dir { pub(super) canonical: PathBuf, _scratch: ScratchDir }
pub(super) fn temp(name: &str) -> Dir {
    let scratch = ScratchDir::new(&format!("models-{name}"));
    std::fs::create_dir_all(&scratch).unwrap();
    Dir { canonical: std::fs::canonicalize(&scratch).unwrap(), _scratch: scratch }
}
#[cfg(unix)]
pub(super) fn exited(code: i32) -> ExitStatus { std::os::unix::process::ExitStatusExt::from_raw(code << 8) }
#[cfg(windows)]
pub(super) fn exited(code: u32) -> ExitStatus { std::os::windows::process::ExitStatusExt::from_raw(code) }
pub(super) fn entry(id: &str, kind: &str) -> ManifestEntry {
    ManifestEntry { id: id.into(), kind: kind.into(), shape: None, runtime: "onnx".into(), url: String::new(),
        sha256: String::new(), weights_id: String::new(), files: Vec::new(), is_default: true }
}
pub(super) fn sha(bytes: &[u8]) -> String { Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect() }
pub(super) const WEIGHTS_ID: &str = "tiny-entry/q4-s42/best@8bb38b85313bb46a1d96648fbb6dfcb109d0e96780d9bf4f2894fea10fab9aac";

pub(super) fn extractor_files(receipt: Option<&str>) -> Vec<(String, Vec<u8>)> {
    let mut files = vec![
        ("prefill_b.onnx".to_string(), b"prefill".to_vec()),
        ("prefill_b.onnx.data".to_string(), b"prefill-data".to_vec()),
        ("decode_b.onnx".to_string(), b"decode".to_vec()),
        ("decode_b.onnx.data".to_string(), b"decode-data".to_vec()),
        ("tokenizer.json".to_string(), b"{}".to_vec()),
    ];
    if let Some(receipt) = receipt { files.push(("export-receipt.json".to_string(), receipt.as_bytes().to_vec())); }
    files
}

pub(super) fn receipt(weights: &str) -> String {
    format!(r#"{{"schema_version":1,"weights_id":"{weights}","prefill_tokens":1024,"measured_peak_bytes":4007839856}}"#)
}

/// A tarball of `files` at `path`, and the manifest entry for it.
fn tarball(root: &Path, name: &str, files: &[(String, Vec<u8>)]) -> (PathBuf, Vec<PinnedFile>) {
    let source = root.join(format!("{name}-source"));
    std::fs::create_dir_all(&source).unwrap();
    for (file, bytes) in files { std::fs::write(source.join(file), bytes).unwrap(); }
    let path = root.join(format!("{name}.tar.gz"));
    let status = Command::new("tar").arg("-czf").arg(&path).arg("-C").arg(&source).arg(".").status().unwrap();
    assert!(status.success());
    let pins = files.iter().map(|(file, bytes)| PinnedFile { path: file.clone(), sha256: sha(bytes), bytes: bytes.len() as i64 }).collect();
    (path, pins)
}

pub(super) fn manifest_json(id: &str, url: &Path, archive: &str, pins: &[PinnedFile], weights: &str) -> String {
    let files: Vec<Value> = pins.iter().map(|p| serde_json::json!({"path": p.path, "sha256": p.sha256, "bytes": p.bytes})).collect();
    serde_json::json!({"schema_version": 1, "packages": [{"id": id, "kind": "extractor", "runtime": "onnx",
        "url": format!("file://{}", url.display()), "sha256": archive, "weights_id": weights,
        "files": files, "default": true}]}).to_string()
}

pub(super) fn manifest_with_runtime(runtime: &str) -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!({
        "schema_version": 1,
        "packages": [{
            "id": "p", "kind": "extractor", "runtime": runtime,
            "url": "https://example.test/p.tar.gz",
            "sha256": "8bb38b85313bb46a1d96648fbb6dfcb109d0e96780d9bf4f2894fea10fab9aac",
            "weights_id": WEIGHTS_ID,
            "files": [{"path": "model.onnx", "bytes": 1,
                "sha256": "8bb38b85313bb46a1d96648fbb6dfcb109d0e96780d9bf4f2894fea10fab9aac"}]
        }]
    })).unwrap()
}

pub(super) fn manifest_with_defaults(entries: &[(&str, &str, &str, bool)]) -> Vec<u8> {
    let packages: Vec<Value> = entries.iter().map(|(id, kind, runtime, is_default)| {
        serde_json::json!({
            "id": id, "kind": kind, "runtime": runtime, "default": is_default,
            "url": "https://example.test/p.tar.gz",
            "sha256": "8bb38b85313bb46a1d96648fbb6dfcb109d0e96780d9bf4f2894fea10fab9aac",
            "weights_id": WEIGHTS_ID,
            "files": [{"path": "model.onnx", "bytes": 1,
                "sha256": "8bb38b85313bb46a1d96648fbb6dfcb109d0e96780d9bf4f2894fea10fab9aac"}]
        })
    }).collect();
    serde_json::to_vec(&serde_json::json!({"schema_version": 1, "packages": packages})).unwrap()
}

pub(super) struct Setup { _dir: Dir, pub(super) root: PathBuf, pub(super) settings: PathBuf, pub(super) installer: ModelPackageInstaller, pub(super) entry: ManifestEntry }

pub(super) fn setup(name: &str, files: &[(String, Vec<u8>)], archive_override: Option<&str>, weights: &str) -> Setup {
    let dir = temp(name);
    let root = dir.canonical.clone();
    let settings = root.join("settings");
    std::fs::create_dir_all(&settings).unwrap();
    std::fs::write(settings.join("config.json"), r#"{"daemon":{"stats_store":"/kept"},"fact_extraction":{"provider":"tiny"}}"#).unwrap();
    let (path, pins) = tarball(&root, "pkg", files);
    let archive = archive_override.map(str::to_owned).unwrap_or_else(|| crate::core::release::sha256_hex(&path).unwrap());
    let manifest = ModelsManifest::from_slice(manifest_json("kgf-tiny-q4", &path, &archive, &pins, weights).as_bytes()).unwrap();
    Setup { _dir: dir, root, settings: settings.clone(), installer: installer(&settings),
            entry: manifest.packages[0].clone() }
}

pub(super) fn leftovers(models: &Path) -> Vec<String> {
    std::fs::read_dir(models).map(|e| e.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with('.')).collect()).unwrap_or_default()
}

/// A tarball of a directory tree under `root`, and the pins of its files.
pub(super) fn tarball_of(root: &Path, name: &str, source: &Path) -> (PathBuf, Vec<PinnedFile>) {
    let path = root.join(format!("{name}.tar.gz"));
    assert!(Command::new("tar").arg("-czf").arg(&path).arg("-C").arg(source).arg(".").status().unwrap().success());
    let pins = model_runtime_kit::regular_files_under(source).unwrap().into_iter().map(|file| {
        let bytes = std::fs::read(source.join(&file)).unwrap();
        PinnedFile { path: file, sha256: sha(&bytes), bytes: bytes.len() as i64 }
    }).collect();
    (path, pins)
}

pub(super) fn entry_for(id: &str, kind: &str, tarball: &Path, pins: Vec<PinnedFile>) -> ManifestEntry {
    ManifestEntry { id: id.into(), kind: kind.into(), shape: None, runtime: "candle".into(),
        url: format!("file://{}", tarball.display()), sha256: crate::core::release::sha256_hex(tarball).unwrap(),
        weights_id: WEIGHTS_ID.into(), files: pins, is_default: true }
}

pub(super) fn finder_source(root: &Path) -> (PathBuf, String) {
    let dir = root.join("finders-source");
    std::fs::create_dir_all(dir.join("templates")).unwrap();
    let conformance = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../packages/kits/FactExtractionKit/Tests/Conformance");
    let templates = conformance.join("template_projection_v2_templates");
    let (mut files, mut identity) = (serde_json::Map::new(), String::new());
    for name in ["age.json", "event.json"] {
        let text = std::fs::read(templates.join(name)).unwrap();
        std::fs::write(dir.join("templates").join(name), &text).unwrap();
        identity += &format!("{name}\t{}\n", sha(&text));
        files.insert(name.into(), sha(&text).into());
    }
    let digest = sha(identity.as_bytes());
    let group = |variant: &str, model: &str, template: &str| serde_json::json!({
        "variants": [{"id": variant, "model": model}], "templates": [template], "trusted": {template: variant},
        "cut": {variant: {template: {"byte": 128}}},
        "curves": {"K": 330, "KF": 330, "L_table": {variant: {template: (0..256).collect::<Vec<u16>>()}}}});
    let router = serde_json::to_vec(&serde_json::json!({"schema_version": 1, "threshold_mode": "bins", "ceiling": 10,
        "groups": {"factoid": group("factoid_gliclass_plain", "gliclass", "age"),
                   "fact": group("fact_arctic_plain", "arctic", "event")}})).unwrap();
    std::fs::write(dir.join("router_config.json"), &router).unwrap();
    std::fs::write(dir.join("selector_manifest.json"), serde_json::to_vec(&serde_json::json!({
        "schema_version": 3, "architecture": "kgf-finders-v2", "template_sha256": digest,
        "template_files_sha256": files, "template_identity_format": "filename-tab-sha256-newline-v1",
        "router_config_sha256": sha(&router),
        "finders": {
            "factoid": {"labels": ["age"], "label_texts": {"age": "age: the stated age of a person in years"},
                        "variants": {"factoid_gliclass_plain": ["factoid_gliclass"]}},
            "fact": {"labels": ["event"], "label_texts": {"event": "event: a completed personal event or experience"},
                     "variants": {"fact_arctic_plain": ["fact_arctic"]}}}
    })).unwrap()).unwrap();
    std::fs::write(dir.join("vocab.txt"), "[PAD]\n[UNK]\n[CLS]\n[SEP]\nage\n").unwrap();
    let gliclass_tokenizer = std::fs::read(conformance.join("gliclass_tokenizer_v1.json")).unwrap();
    let gliclass_files: [(&str, &[u8]); 2] = [("model.onnx", b""), ("tokenizer.json", &gliclass_tokenizer)];
    let arctic_files: [(&str, &[u8]); 2] = [("model.onnx", b""), ("vocab.txt", b"[PAD]\n[UNK]\n[CLS]\n[SEP]\nevent\n")];
    let arctic_inputs: Vec<Value> = ["input_high", "input_mid", "input_low", "attention_mask"].iter()
        .map(|name| serde_json::json!({"name": name, "dtype": "Float16"})).collect();
    let gliclass_inputs: Vec<Value> = ["input_high", "input_mid", "input_low", "attention_mask", "label_pool"].iter()
        .map(|name| serde_json::json!({"name": name, "dtype": "Float16"})).collect();
    for (name, member, files) in [
        ("factoid_gliclass", serde_json::json!({"schema_version": 2, "architecture": "gliclass-finder-member-v1",
            "runtime": "gliclass-onnx", "labels": ["age"], "max_labels": 1, "sequence_length": 1088,
            "temperature": 1.44, "class_token_pooling": "first", "inputs": gliclass_inputs,
            "id_split": {"base": 64, "inputs": ["input_high", "input_mid", "input_low"], "dtype": "Float16"}}),
            gliclass_files.as_slice()),
        ("fact_arctic", serde_json::json!({"schema_version": 1, "architecture": "arctic-finder-member-v1",
            "heads": {"categories": {"kind": "multilabel", "labels": ["event"]}}, "head_hidden_size": 8, "temperature": 0.75,
            "output": {"name": "logits", "width": 1, "heads": [{"name": "categories", "width": 1, "columns": [0, 1]}]},
            "inputs": arctic_inputs,
            "id_split": {"base": 64, "inputs": ["input_high", "input_mid", "input_low"], "dtype": "Float16"}}),
            arctic_files.as_slice())] {
        std::fs::create_dir_all(dir.join(name)).unwrap();
        std::fs::write(dir.join(name).join("member_manifest.json"), serde_json::to_vec(&member).unwrap()).unwrap();
        for (file, bytes) in files { std::fs::write(dir.join(name).join(file), bytes).unwrap(); }
        std::fs::write(dir.join(name).join("export-receipt.json"), r#"{"schema_version":1,"measured_peak_bytes":300000000}"#).unwrap();
    }
    (dir, digest)
}
