//! `ModelPackageInstaller::install` takes an `onnx` manifest entry, fetches its
//! `file` tarball, unpacks it and places the package under the settings
//! directory's `models/<id>`, recording the `onnx` runtime.
//!
//! Integration kind: real files, a tar subprocess and the installer's rename.

// Keep the test program's native SQLCipher dependency explicit, as tests/main.rs
// does (packages/libs/SQLCipher/AGENTS.md, Swift and Rust mapping).
extern crate sqlcipher;

#[path = "../support/onnx_tarball.rs"]
mod onnx_tarball;

use model_runtime_kit::InstalledModelPackage;
use mootx01_cli::commands::models::{system_fetch, InstallOutcome, ManifestEntry, ModelPackageInstaller};
use onnx_tarball::tarball_of;
use sha2::{Digest, Sha256};
use tempfile::TempDir;

const WEIGHTS_ID: &str = "tiny-entry/q4-s42/best@8bb38b85313bb46a1d96648fbb6dfcb109d0e96780d9bf4f2894fea10fab9aac";

fn sha(bytes: &[u8]) -> String { Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect() }

/// Proves the installer selects and places an `onnx` entry with validation
/// stubbed; it does not prove that validation accepts an onnx package.
#[test]
fn rust_installs_an_onnx_package() {
    let scratch = TempDir::new().unwrap();
    let root = std::fs::canonicalize(scratch.path()).unwrap();
    let source = root.join("source");
    std::fs::create_dir_all(&source).unwrap();
    std::fs::write(source.join("model.onnx"), b"fixture").unwrap();
    let (tarball, pins) = tarball_of(&root, "onnx", &source);
    let entry = ManifestEntry { id: "p".into(), kind: "extractor".into(), shape: None, runtime: "onnx".into(),
        url: format!("file://{}", tarball.display()), sha256: sha(&std::fs::read(&tarball).unwrap()),
        weights_id: WEIGHTS_ID.into(), files: pins, is_default: true };
    let settings = root.join("settings");
    let installer = ModelPackageInstaller {
        settings_dir: settings.clone(),
        runtimes: vec!["onnx".into(), "candle".into()],
        validate: Box::new(|_, _, _| Ok(Some(WEIGHTS_ID.into()))),
        keys: Box::new(|_, _| Ok(Vec::new())),
        fetch: Box::new(system_fetch),
        rename: Box::new(|from, to| std::fs::rename(from, to)),
        compile: None,
    };
    let target = settings.join("models/p");
    assert_eq!(installer.install(&entry, None), InstallOutcome::Installed {
        id: "p".into(), directory: target.clone(), weights_id: WEIGHTS_ID.into() });
    assert_eq!(InstalledModelPackage::read(&target).unwrap().unwrap().runtime, "onnx");
}
