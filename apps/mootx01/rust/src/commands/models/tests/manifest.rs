// codechi:test rit
//! commands/models/tests/manifest.rs — the models manifest's parse rules, package URLs and manifest paths.

use std::path::PathBuf;

use super::support::{manifest_with_defaults, manifest_with_runtime, temp, WEIGHTS_ID};
use crate::commands::models::package_url::{file_url_path, is_package_url};
use crate::commands::models::ModelsManifest;

#[test]
fn manifest_base_and_adapter_packages() {
    for kind in ["base", "adapter"] {
        let bytes = manifest_with_defaults(&[("p", kind, "onnx", false), ("q", kind, "coreai", false)]);
        let mut input: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        for package in input["packages"].as_array_mut().unwrap() {
            package["weights_id"] = "model@0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".into();
        }
        let result = ModelsManifest::from_slice(&serde_json::to_vec(&input).unwrap());
        let manifest = result.unwrap_or_else(|error| panic!("{kind} shared tarball: {error}"));
        assert_eq!(manifest.packages.len(), 2, "{kind} shared tarball");
        for (entry, runtime) in manifest.packages.iter().zip(["onnx", "coreai"]) {
            assert_eq!((entry.kind.as_str(), entry.runtime.as_str()), (kind, runtime), "{kind} {runtime}");
            assert_eq!(entry.weights_digest(), "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef", "{kind} {runtime}");
        }
    }
    for (kind, runtime) in [("base", "onnx"), ("adapter", "coreai")] {
        let manifest = ModelsManifest::from_slice(&manifest_with_defaults(&[("p", kind, runtime, true)]))
            .unwrap_or_else(|error| panic!("{kind} {runtime} default: {error}"));
        assert!(manifest.packages[0].is_default, "{kind} {runtime} default");
    }
    for (kind, runtime, expected) in [
        ("base", "candle", "models manifest entry p: a base runtime is coreai or onnx"),
        ("adapter", "candle", "models manifest entry p: an adapter runtime is coreai or onnx"),
        ("unknown", "onnx", "models manifest entry p: kind is not finder, extractor, judge, base or adapter"),
    ] {
        let bytes = manifest_with_defaults(&[("p", kind, runtime, false)]);
        assert_eq!(ModelsManifest::from_slice(&bytes), Err(expected.into()), "{kind} {runtime}");
    }
}

#[test]
fn manifest_counts_default_bases_and_leaves_default_adapters_unlimited() {
    for (name, entries, expected) in [
        ("two bases for this port", vec![("b1", "base", "onnx", true), ("b2", "base", "onnx", true)],
            Err("models manifest names more than one default base for this port, which takes onnx or candle")),
        ("one base and three adapters", vec![("b", "base", "onnx", true), ("a1", "adapter", "onnx", true),
            ("a2", "adapter", "onnx", true), ("a3", "adapter", "onnx", true)], Ok(4)),
        ("one base per port", vec![("b1", "base", "coreai", true), ("b2", "base", "onnx", true)], Ok(2)),
    ] {
        let result = ModelsManifest::from_slice(&manifest_with_defaults(&entries)).map(|manifest| manifest.packages.len());
        assert_eq!(result, expected.map_err(String::from), "{name}");
    }
}

#[test]
fn manifest_accepts_the_onnx_runtime() {
    let manifest = ModelsManifest::from_slice(&manifest_with_runtime("onnx")).unwrap();
    assert_eq!(manifest.packages.len(), 1);
    assert_eq!(manifest.packages[0].runtime, "onnx");
}

#[test]
fn manifest_refuses_onnx_and_candle_defaults_for_the_same_kind() {
    let bytes = manifest_with_defaults(&[
        ("onnx-judge", "judge", "onnx", true),
        ("candle-judge", "judge", "candle", true),
    ]);
    let result = ModelsManifest::from_slice(&bytes);
    assert!(result.is_err(), "two judge defaults for this port must be refused");
    assert_eq!(result.unwrap_err(),
        "models manifest names more than one default judge for this port, which takes onnx or candle");
}

#[test]
fn manifest_accepts_multiple_coreai_defaults_for_the_same_kind() {
    let bytes = manifest_with_defaults(&[
        ("coreai-judge-one", "judge", "coreai", true),
        ("coreai-judge-two", "judge", "coreai", true),
    ]);
    assert_eq!(ModelsManifest::from_slice(&bytes).map(|manifest| manifest.packages.len()), Ok(2));
}

#[test]
fn manifest_accepts_port_defaults_for_different_kinds() {
    let bytes = manifest_with_defaults(&[
        ("onnx-finder", "finder", "onnx", true),
        ("candle-judge", "judge", "candle", true),
        ("candle-extractor", "extractor", "candle", true),
    ]);
    assert_eq!(ModelsManifest::from_slice(&bytes).map(|manifest| manifest.packages.len()), Ok(3));
}

#[test]
fn manifest_accepts_coreai_and_onnx_defaults_for_the_same_kind() {
    let bytes = manifest_with_defaults(&[
        ("coreai-judge", "judge", "coreai", true),
        ("onnx-judge", "judge", "onnx", true),
    ]);
    assert_eq!(ModelsManifest::from_slice(&bytes).map(|manifest| manifest.packages.len()), Ok(2));
}

#[test]
fn manifest_accepts_a_default_and_nondefault_for_the_same_kind() {
    let bytes = manifest_with_defaults(&[
        ("onnx-judge", "judge", "onnx", true),
        ("candle-judge", "judge", "candle", false),
    ]);
    assert_eq!(ModelsManifest::from_slice(&bytes).map(|manifest| manifest.packages.len()), Ok(2));
}

#[test]
fn manifest_reports_the_first_broken_kind_in_kinds_order() {
    let bytes = manifest_with_defaults(&[
        ("candle-judge", "judge", "candle", true),
        ("onnx-judge", "judge", "onnx", true),
        ("onnx-extractor", "extractor", "onnx", true),
        ("candle-extractor", "extractor", "candle", true),
    ]);
    let result = ModelsManifest::from_slice(&bytes);
    assert!(result.is_err(), "multiple defaults for this port must be refused");
    assert_eq!(result.unwrap_err(),
        "models manifest names more than one default extractor for this port, which takes onnx or candle");
}

#[test]
fn manifest_refuses_an_unknown_runtime_naming_all_three() {
    assert_eq!(ModelsManifest::from_slice(&manifest_with_runtime("gliclass")).unwrap_err(),
        "models manifest entry p: runtime is not coreai, candle or onnx");
}

#[test]
fn the_manifest_refuses_float_negative_and_overflowing_integers_and_bad_values() {
    let pins = r#"[{"path":"a","sha256":"8bb38b85313bb46a1d96648fbb6dfcb109d0e96780d9bf4f2894fea10fab9aac","bytes":1}]"#;
    let entry = |extra: &str| format!(r#"{{"id":"p","kind":"extractor","runtime":"candle","url":"https://example.test/p.tar.gz","sha256":"8bb38b85313bb46a1d96648fbb6dfcb109d0e96780d9bf4f2894fea10fab9aac","weights_id":"{WEIGHTS_ID}","files":{pins}{extra}}}"#);
    let valid = format!(r#"{{"schema_version":1,"packages":[{}]}}"#, entry(""));
    assert_eq!(ModelsManifest::from_slice(valid.as_bytes()).unwrap().packages.len(), 1);
    for schema in ["1.0", "1e0", "-1", "4294967297", "\"1\"", "true"] {
        let text = format!(r#"{{"schema_version":{schema},"packages":[{}]}}"#, entry(""));
        assert!(ModelsManifest::from_slice(text.as_bytes()).is_err(), "schema_version {schema}");
    }
    for extra in [r#","shape":"fact""#, r#","default":"yes""#] {
        let text = format!(r#"{{"schema_version":1,"packages":[{}]}}"#, entry(extra));
        assert!(ModelsManifest::from_slice(text.as_bytes()).is_err(), "{extra}");
    }
    for (from, to) in [("https://example.test", "http://example.test"), ("https://example.test", "file://evil.test"),
                       ("\"bytes\":1", "\"bytes\":1.0"), ("\"bytes\":1", "\"bytes\":-1"), ("best@", "best#"),
                       ("\"kind\":\"extractor\"", "\"kind\":\"selector\""), ("\"id\":\"p\"", "\"id\":\"../p\"")] {
        assert!(valid.contains(from), "{from}");
        assert!(ModelsManifest::from_slice(valid.replacen(from, to, 1).as_bytes()).is_err(), "{to}");
    }
    let twice = format!(r#"{{"schema_version":1,"packages":[{},{}]}}"#, entry(""), entry(""));
    assert!(ModelsManifest::from_slice(twice.as_bytes()).unwrap_err().contains("twice"));
}

#[test]
fn package_urls_and_manifest_paths_read_as_in_swift() {
    assert!(is_package_url("https://example.test/p.tar.gz"));
    assert!(is_package_url("file:///tmp/p%20q.tar.gz"));
    assert!(is_package_url("file://localhost/tmp/p.tar.gz"));
    for bad in ["https:///p", "http://example.test/p", "FILE:///tmp/p", "file://evil/p", "file:///tmp/p?x",
                "file:///tmp/p#x", "file:///tmp/p%2", "file:///tmp/p%zz", "file://tmp/p"] {
        assert!(!is_package_url(bad), "{bad}");
    }
    assert_eq!(file_url_path("file:///tmp/p%20q").unwrap(), PathBuf::from("/tmp/p q"));
    // A symlinked manifest is refused, as Swift refuses it.
    let dir = temp("manifest-link");
    std::fs::write(dir.canonical.join("models.json"), br#"{"schema_version":1,"packages":[]}"#).unwrap();
    assert!(ModelsManifest::load(&dir.canonical.join("models.json").display().to_string()).is_ok());
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(dir.canonical.join("models.json"), dir.canonical.join("link.json")).unwrap();
        assert!(ModelsManifest::load(&dir.canonical.join("link.json").display().to_string()).unwrap_err().contains("is not a readable file"));
    }
}
