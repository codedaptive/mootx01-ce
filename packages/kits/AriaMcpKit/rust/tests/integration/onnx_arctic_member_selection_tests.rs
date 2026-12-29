// codechi:test rit
use std::{os::unix::fs::PermissionsExt, path::{Path, PathBuf}};
use fact_extraction_kit::{FactExtractionError, FactExtractionRequest, FactSourceSpan};
use fact_extraction_kit_providers::native_fact_package::NativeTinyFactPackage;
use model_runtime_kit::{mootai_child::{MootAIChild, MootAIChildLimits}, RuntimeFailure};
use sha2::{Digest, Sha256};
use aria_mcp::process_model_runtime::native_package_fixtures::write_tiny_package;
use fact_extraction_kit_providers::test_support::model_naming_weights;
use crate::scratch::ScratchDir;

const STUB: &str = r#"#!/usr/bin/python3 -I
import json, os, struct, sys
root = os.path.dirname(os.path.realpath(__file__))
def read_exact(n):
    data = b''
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
    request = json.loads(read_exact(struct.unpack('>I', header)[0]))
    if 'classifierLoad' in request:
        descriptor = request['classifierLoad']['descriptor']
        with open(os.path.join(root, 'requests'), 'a') as out:
            out.write(json.dumps(descriptor) + '\n')
    response = {'protocolVersion': request['protocolVersion'], 'requestId': request['requestId'],
                'error': 'refused', 'runtimeFailure': 'assetMismatch'}
    body = json.dumps(response).encode()
    sys.stdout.buffer.write(struct.pack('>I', len(body)) + body)
    sys.stdout.buffer.flush()
"#;
fn sha(bytes: &[u8]) -> String { format!("{:x}", Sha256::digest(bytes)) }
fn package(root: &Path) -> PathBuf {
    let dir = root.join("finders");
    std::fs::create_dir_all(dir.join("templates")).unwrap();
    let templates = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../FactExtractionKit/Tests/Conformance/template_projection_v2_templates");
    let mut files = serde_json::Map::new();
    let mut identity = String::new();
    for name in ["age.json", "event.json"] {
        let text = std::fs::read(templates.join(name)).unwrap();
        std::fs::write(dir.join("templates").join(name), &text).unwrap();
        let digest = sha(&text);
        identity += &format!("{name}\t{digest}\n");
        files.insert(name.into(), digest.into());
    }
    let group = |variant: &str, model: &str, template: &str| serde_json::json!({
        "variants": [{"id": variant, "model": model}], "templates": [template], "trusted": {template: variant},
        "cut": {variant: {template: {"byte": 128}}},
        "curves": {"K": 330, "KF": 330, "L_table": {variant: {template: (0..256).collect::<Vec<u16>>()}}}});
    let router = serde_json::to_vec(&serde_json::json!({"schema_version": 1, "threshold_mode": "bins", "ceiling": 10,
        "groups": {"factoid": group("factoid_gliclass_plain", "gliclass", "age"),
                   "fact": group("fact_arctic_plain", "arctic", "event")}})).unwrap();
    std::fs::write(dir.join("router_config.json"), &router).unwrap();
    let manifest = serde_json::json!({"schema_version": 3, "architecture": "kgf-finders-v2", "template_sha256": sha(identity.as_bytes()),
        "template_files_sha256": files, "template_identity_format": "filename-tab-sha256-newline-v1", "router_config_sha256": sha(&router),
        "finders": {"factoid": {"labels": ["age"], "label_texts": {"age": "age: the stated age of a person in years"},
                    "variants": {"factoid_gliclass_plain": ["factoid_gliclass"]}},
                    "fact": {"labels": ["event"], "label_texts": {"event": "event: a completed personal event or experience"},
                    "variants": {"fact_arctic_plain": ["fact_arctic"]}}}});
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
        let member_dir = dir.join(name);
        std::fs::create_dir_all(&member_dir).unwrap();
        std::fs::write(member_dir.join("member_manifest.json"), serde_json::to_vec(&member).unwrap()).unwrap();
        std::fs::write(member_dir.join("export-receipt.json"), r#"{"schema_version":1,"measured_peak_bytes":300000000}"#).unwrap();
        if name == "fact_arctic" {
            std::fs::write(member_dir.join("model.onnx"), model_naming_weights("model.onnx.data")).unwrap();
            std::fs::write(member_dir.join("model.onnx.data"), "onnx weights").unwrap();
            std::fs::write(member_dir.join("vocab.txt"), "[PAD]\n[UNK]\n[CLS]\n[SEP]\nevent\n").unwrap();
        } else {
            std::fs::write(member_dir.join("model.onnx"), "placeholder").unwrap();
            std::fs::copy(Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../FactExtractionKit/Tests/Conformance/gliclass_tokenizer_v1.json"), member_dir.join("tokenizer.json")).unwrap();
        }
    }
    dir
}
fn selection_case(coreai: bool) {
    if crate::reexec::run_in_child() { return; }
    let scratch = ScratchDir::new("onnx-arctic-selection");
    let onnx_asset = scratch.join("tiny");
    write_tiny_package(&onnx_asset, 1_073_741_824);
    let selector = package(scratch.path());
    if coreai { std::fs::write(selector.join("fact_arctic/selector.aimodel"), "placeholder").unwrap(); }
    let executable = scratch.join("mootai");
    std::fs::write(&executable, STUB).unwrap();
    std::fs::set_permissions(&executable, std::fs::Permissions::from_mode(0o700)).unwrap();
    aria_mcp::process_model_runtime::set_mootai_child(
        MootAIChild::new(&executable, vec!["serve".into()], MootAIChildLimits::new(0, 0), None).unwrap());
    let selected = aria_mcp::process_model_runtime::tiny_extractor_selected(
        &onnx_asset, &onnx_asset.join("tokenizer.json"), NativeTinyFactPackage::REVISION, "onnx-member".into(), Some(&selector), None,
        &Default::default(), None, None, None);
    if coreai {
        assert!(matches!(selected, Err(RuntimeFailure::UnsupportedPackage)), "expected unsupportedPackage at selection");
        assert!(!scratch.join("requests").exists(), "no member load should reach the child");
        return;
    }
    let extractor = match selected { Ok(value) => value, Err(error) => panic!("ONNX member selection refused: {error}") };
    let text = "Ada Lovelace was 36 when she died.";
    let request = FactExtractionRequest { source_id: "ada".into(), source_digest: sha(text.as_bytes()), source_text: text.into(),
        eligible_source_spans: vec![FactSourceSpan { start: 0, end: text.chars().count(), start_utf8_byte: 0, end_utf8_byte: text.len() }],
        maximum_facts: 16 };
    let result = extractor.extract(&request);
    let requests = std::fs::read_to_string(scratch.join("requests")).unwrap_or_default();
    assert_eq!(result.err(), Some(FactExtractionError::Unavailable("finder member: assetMismatch".into())), "requests: {requests}");
    let descriptors: Vec<serde_json::Value> = requests.lines().map(|line| serde_json::from_str(line).unwrap()).collect();
    let arctic = descriptors.iter().find(|d| d["architecture"] == "arctic-finder-member-v1");
    assert!(arctic.is_some(), "Arctic classifierLoad missing: {requests}");
    let arctic = arctic.unwrap();
    assert_eq!(arctic["backendABI"], "onnx-arctic-selector-v1", "requests: {requests}");
    assert_eq!(arctic["precision"], "fp16", "requests: {requests}");
    assert_eq!(arctic["tokenizerHash"], "", "requests: {requests}");
    let names: Vec<&str> = arctic["assets"].as_array().unwrap().iter().map(|asset| asset["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["export-receipt.json", "member_manifest.json", "model.onnx", "model.onnx.data", "vocab.txt"], "requests: {requests}");
}

#[test]
fn onnx_member_selection_reaches_child() { selection_case(false); }
#[test]
fn coreai_member_selection_refuses_before_load() { selection_case(true); }
