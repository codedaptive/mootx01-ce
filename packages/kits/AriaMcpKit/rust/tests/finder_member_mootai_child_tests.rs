// codechi:test rit
//! The product's model runtime routes a finder member into the mootai child.
//!
//! With a mootai child installed in the process-wide slot
//! (`aria_mcp::process_model_runtime::set_mootai_child`), a finder pass through
//! the product's extractor (`tiny_extractor_selected`, whose model runtime is
//! `process_model_runtime::manager()`) loads its member in the child. The child
//! here is a framed-protocol stub, not the built mootai (this crate builds
//! none): it records each launch and each request, and refuses every request
//! with the typed runtime failure `assetMismatch`. The test checks that exactly
//! one child starts, that the member's load reached it, and that the finders
//! report the child's refusal typed, `Unavailable("finder member: assetMismatch")`.
//!
//! Rust-only: the Swift port has no native finder runtime in this zone.
//!
//! # Isolation
//!
//! The child slot is a first-wins process-wide `OnceLock`, so the test runs in
//! a fresh child process (`crate::reexec`).

#![cfg(all(feature = "arctic-selector", unix))]

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use fact_extraction_kit::{FactExtractionError, FactExtractionRequest, FactSourceSpan};
use fact_extraction_kit_providers::native_fact_package::NativeTinyFactPackage;
use model_runtime_kit::mootai_child::{MootAIChild, MootAIChildLimits};
use sha2::{Digest, Sha256};

use aria_mcp::process_model_runtime::native_package_fixtures::write_tiny_package;
use fact_extraction_kit_providers::test_support::model_naming_weights;
use crate::scratch::ScratchDir;

/// The template library the fixture finders cover, from the FactExtractionKit
/// conformance fixtures, relative to this crate's manifest directory.
const TEMPLATES: &str = "../../FactExtractionKit/Tests/Conformance/template_projection_v2_templates";
const GLICLASS_TOKENIZER: &str = "../../FactExtractionKit/Tests/Conformance/gliclass_tokenizer_v1.json";

/// The stub mootai: reads length-prefixed JSON requests on stdin and answers
/// each with the typed runtime failure `assetMismatch`. Each launch appends one
/// line to `launches` and each request's operation keys to `requests`, both
/// beside the script.
const STUB_MOOTAI: &str = r#"#!/usr/bin/python3 -I
import json, os, struct, sys
root = os.path.dirname(os.path.realpath(__file__))
with open(os.path.join(root, "launches"), "a") as launches:
    launches.write(" ".join(sys.argv[1:]) + "\n")
def read_exact(n):
    data = b""
    while len(data) < n:
        part = sys.stdin.buffer.read(n - len(data))
        if not part:
            return None
        data += part
    return data
while True:
    header = read_exact(4)
    if header is None:
        break
    request = json.loads(read_exact(struct.unpack(">I", header)[0]))
    keys = sorted(k for k in request if k not in ("protocolVersion", "requestId"))
    architecture = request.get("classifierLoad", {}).get("descriptor", {}).get("architecture", "")
    with open(os.path.join(root, "requests"), "a") as requests:
        requests.write(",".join(keys) + " " + architecture + "\n")
    response = {"protocolVersion": request["protocolVersion"], "requestId": request["requestId"],
                "error": "stub mootai refuses the member", "runtimeFailure": "assetMismatch"}
    body = json.dumps(response).encode()
    sys.stdout.buffer.write(struct.pack(">I", len(body)) + body)
    sys.stdout.buffer.flush()
"#;

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn finder_package(root: &Path) -> PathBuf {
    let dir = root.join("finders");
    std::fs::create_dir_all(dir.join("templates")).unwrap();
    let templates = Path::new(env!("CARGO_MANIFEST_DIR")).join(TEMPLATES);
    let mut files = serde_json::Map::new();
    let mut identity = String::new();
    for name in ["age.json", "event.json"] {
        let text = std::fs::read(templates.join(name)).unwrap();
        std::fs::write(dir.join("templates").join(name), &text).unwrap();
        let sha = sha256_hex(&text);
        identity += &format!("{name}\t{sha}\n");
        files.insert(name.into(), sha.into());
    }
    let digest = sha256_hex(identity.as_bytes());
    let group = |variant: &str, model: &str, template: &str| {
        serde_json::json!({
            "variants": [{"id": variant, "model": model}], "templates": [template], "trusted": {template: variant},
            "cut": {variant: {template: {"byte": 128}}},
            "curves": {"K": 330, "KF": 330, "L_table": {variant: {template: (0..256).collect::<Vec<u16>>()}}}})
    };
    let router = serde_json::to_vec(&serde_json::json!({"schema_version": 1, "threshold_mode": "bins", "ceiling": 10,
        "groups": {"factoid": group("factoid_gliclass_plain", "gliclass", "age"),
                   "fact": group("fact_arctic_plain", "arctic", "event")}}))
    .unwrap();
    std::fs::write(dir.join("router_config.json"), &router).unwrap();
    let manifest = serde_json::json!({
        "schema_version": 3, "architecture": "kgf-finders-v2", "template_sha256": digest,
        "template_files_sha256": files, "template_identity_format": "filename-tab-sha256-newline-v1",
        "router_config_sha256": sha256_hex(&router),
        "finders": {
            "factoid": {"labels": ["age"], "label_texts": {"age": "age: the stated age of a person in years"},
                        "variants": {"factoid_gliclass_plain": ["factoid_gliclass"]}},
            "fact": {"labels": ["event"], "label_texts": {"event": "event: a completed personal event or experience"},
                     "variants": {"fact_arctic_plain": ["fact_arctic"]}}
        }
    });
    std::fs::write(dir.join("selector_manifest.json"), serde_json::to_vec(&manifest).unwrap()).unwrap();
    std::fs::write(dir.join("vocab.txt"), "[PAD]\n[UNK]\n[CLS]\n[SEP]\nage\n").unwrap();
    let float16 = |name: &str| serde_json::json!({"name": name, "dtype": "Float16"});
    let members = [
        ("factoid_gliclass", serde_json::json!({"schema_version": 2, "architecture": "gliclass-finder-member-v1",
            "runtime": "gliclass-onnx", "labels": ["age"], "max_labels": 1, "sequence_length": 1088,
            "temperature": 1.44, "class_token_pooling": "average",
            "inputs": [
                {"name": "input_high", "dtype": "Float16"}, {"name": "input_mid", "dtype": "Float16"},
                {"name": "input_low", "dtype": "Float16"}, {"name": "attention_mask", "dtype": "Float16"},
                {"name": "label_pool", "dtype": "Float16"}],
            "id_split": {"base": 64, "inputs": ["input_high", "input_mid", "input_low"], "dtype": "Float16"}})),
        ("fact_arctic", serde_json::json!({"schema_version": 1, "architecture": "arctic-finder-member-v1",
            "heads": {"categories": {"kind": "multilabel", "labels": ["event"]}}, "head_hidden_size": 8, "temperature": 0.75,
            "inputs": [float16("input_high"), float16("input_mid"), float16("input_low"), float16("attention_mask")],
            "id_split": {"base": 64, "inputs": ["input_high", "input_mid", "input_low"], "dtype": "Float16"},
            "output": {"name": "logits", "width": 1, "heads": [{"name": "categories", "width": 1, "columns": [0, 1]}]}})),
    ];
    for (name, member) in members {
        std::fs::create_dir_all(dir.join(name)).unwrap();
        std::fs::write(dir.join(name).join("member_manifest.json"), serde_json::to_vec(&member).unwrap()).unwrap();
        if name == "fact_arctic" {
            std::fs::write(dir.join(name).join("model.onnx"), model_naming_weights("model.onnx.data")).unwrap();
            std::fs::write(dir.join(name).join("model.onnx.data"), "onnx weights").unwrap();
            std::fs::write(dir.join(name).join("vocab.txt"), "[PAD]\n[UNK]\n[CLS]\n[SEP]\nevent\n").unwrap();
        } else {
            std::fs::write(dir.join(name).join("model.onnx"), "placeholder").unwrap();
            std::fs::copy(
                Path::new(env!("CARGO_MANIFEST_DIR")).join(GLICLASS_TOKENIZER),
                dir.join(name).join("tokenizer.json"),
            )
            .unwrap();
        }
        std::fs::write(
            dir.join(name).join("export-receipt.json"),
            r#"{"schema_version":1,"measured_peak_bytes":300000000}"#,
        )
        .unwrap();
    }
    dir
}

#[test]
fn finder_member_routes_into_one_mootai_child_and_surfaces_member_refusal() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("aria-mcp-finder-member-child");
    std::fs::create_dir_all(scratch.path()).unwrap();
    let onnx_asset = scratch.join("tiny");
    write_tiny_package(&onnx_asset, 1_073_741_824);
    let selector = finder_package(scratch.path());
    let executable = scratch.join("mootai");
    std::fs::write(&executable, STUB_MOOTAI).unwrap();
    std::fs::set_permissions(&executable, std::fs::Permissions::from_mode(0o700)).unwrap();
    let child = MootAIChild::new(&executable, vec!["serve".into()], MootAIChildLimits::new(0, 0), None)
        .expect("the stub mootai is an executable file");
    aria_mcp::process_model_runtime::set_mootai_child(child.clone());

    let extractor = aria_mcp::process_model_runtime::tiny_extractor_selected(
        &onnx_asset,
        &onnx_asset.join("tokenizer.json"),
        NativeTinyFactPackage::REVISION,
        "finder-member-child".into(),
        Some(&selector),
        None,
        &Default::default(),
        None,
        None,
        None,
    )
    .expect("the finder-selected extractor builds");
    let text = "Ada Lovelace was 36 when she died.";
    let request = FactExtractionRequest {
        source_id: "ada".into(),
        source_digest: sha256_hex(text.as_bytes()),
        source_text: text.into(),
        eligible_source_spans: vec![FactSourceSpan { start: 0, end: text.chars().count(), start_utf8_byte: 0, end_utf8_byte: text.len() }],
        maximum_facts: 16,
    };
    let error = extractor.extract(&request).expect_err("the stub child refuses the member");
    let requests = std::fs::read_to_string(scratch.join("requests")).unwrap_or_default();
    let launches = std::fs::read_to_string(scratch.join("launches")).unwrap_or_default();
    assert_eq!(
        error,
        FactExtractionError::Unavailable("finder member: assetMismatch".into()),
        "the child's typed refusal comes through the finders; requests:\n{requests}"
    );
    assert!(
        requests.lines().any(|line| line == "classifierLoad arctic-finder-member-v1"
            || line == "classifierLoad gliclass-onnx"),
        "a finder member's load reached the child; requests:\n{requests}"
    );
    assert_eq!(child.child_launches(), 1, "the finder member loads in exactly one mootai child; launches:\n{launches}");
    let started: Vec<&str> = launches.lines().collect();
    assert!(started.len() == 1 && started[0].split(' ').next() == Some("serve"),
        "the stub process started once, as `mootai serve`; launches:\n{launches}");
}
