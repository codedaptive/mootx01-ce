// codechi:test rit
#[test]
fn ladder_hop_objects_lists_the_hops_above_the_stored_version() {
    assert_eq!(
        super::ladder_hop_objects(23),
        "idx_drawers_span_debt, idx_kg_facts_vector_debt, idx_kg_facts_vector_holders dropped; snapshot_registry physical_time, logical_count, node_id"
    );
    assert_eq!(
        super::ladder_hop_objects(22),
        "eventTime NOT NULL, idx_drawers_eventTime; idx_drawers_span_debt, idx_kg_facts_vector_debt, idx_kg_facts_vector_holders dropped; snapshot_registry physical_time, logical_count, node_id"
    );
    assert_eq!(super::ladder_hop_objects(24), "snapshot_registry physical_time, logical_count, node_id");
    assert_eq!(super::ladder_hop_objects(25), "");
}

/// The upgrade reads the selector package a transient estate's own
/// `config.json` names: none configured is `Ok(None)`, a relative path is
/// refused, a v1 GLiClass package is refused by name, and a configured
/// Arctic or finder package yields the library its selector uses.
#[test]
fn installed_template_library_reads_the_estates_selector_package() {
    use genius_locus_kit::{EstateBackend, EstateRecord, EstateRecordKind};
    // Every refusal here comes from an owner function that returns a bare
    // string (`&'static str` or `String`): it must arrive as labelled owner
    // text naming that owner function, never as a typed owner value.
    let owner_text = |owner: &'static str| move |cause: super::StepCause| -> String { match cause {
        super::StepCause::OwnerText { owner: labelled, text } => {
            assert_eq!(labelled, owner, "the owner function is named");
            text
        }
        other => panic!("expected opaque owner text from {owner}, got {other:?}"),
    } };
    let text = owner_text("FactExtractionKit selector_package::installed_template_library");
    let estate = tempfile::tempdir().unwrap();
    let record = EstateRecord { name: "scratch".into(), directory: estate.path().to_path_buf(),
        kind: EstateRecordKind::Transient, backend: EstateBackend::Sqlite };
    assert!(super::installed_template_library(&record).unwrap().is_none());
    let write = |value: serde_json::Value| std::fs::write(estate.path().join("config.json"),
        serde_json::to_vec(&value).unwrap()).unwrap();
    write(serde_json::json!({"fact_extraction": {}}));
    assert!(super::installed_template_library(&record).unwrap().is_none());
    write(serde_json::json!({"fact_extraction": {"selector_package": "relative/package"}}));
    assert!(super::installed_template_library(&record).is_err());
    // Read as activation reads it (`read_fact_config`): a repeated key, and a selector
    // that names no existing directory, are refused.
    std::fs::write(estate.path().join("config.json"),
        br#"{"fact_extraction":{"selector_package":"/a","selector_package":"/b"}}"#).unwrap();
    assert_eq!(super::installed_template_library(&record).err().map(owner_text("AriaMcpKit runtime::read_fact_config")).as_deref(),
        Some("fact extraction configuration repeats a key"));
    write(serde_json::json!({"fact_extraction": {"selector_package": estate.path().join("absent")}}));
    assert_eq!(super::installed_template_library(&record).err().map(owner_text("AriaMcpKit runtime::fact_selector_package")).as_deref(),
        Some("fact_extraction.selector_package must be an absolute directory"));
    let package = tempfile::tempdir().unwrap();
    std::fs::create_dir(package.path().join("templates")).unwrap();
    use sha2::Digest;
    let age = r#"{"schema_version":2,"template":"age","parent":"Demographics","shape":"factoid","bit":0,"fields":["subject","value","qualifier"],"field_types":{"subject":"string","value":"string","qualifier":"string"},"required_fields":["subject","value"],"variants":{},"slot_map":{"subject":["subject"],"value":["age"]},"fixed":{},"extras":[],"projection":{"subject":["subject"],"predicates":[{"predicate":"other_fact","object":"value"}]}}"#;
    std::fs::write(package.path().join("templates/age.json"), age).unwrap();
    let file_sha = format!("{:x}", sha2::Sha256::digest(age.as_bytes()));
    let identity = format!("{:x}", sha2::Sha256::digest(format!("age.json\t{file_sha}\n").as_bytes()));
    let manifest = |sha: &str| serde_json::to_vec(&serde_json::json!({"schema_version": 1,
        "architecture": "arctic-cls-multihead-v1", "template_sha256": sha,
        "head_order": ["categories"], "heads": {"categories": {"kind": "multilabel", "labels": ["age"]}},
        "template_files_sha256": {"age.json": file_sha}, "template_identity_format": "filename-tab-sha256-newline-v1"})).unwrap();
    std::fs::write(package.path().join("selector_manifest.json"), manifest(&identity)).unwrap();
    write(serde_json::json!({"fact_extraction": {"selector_package": package.path()}}));
    let library = super::installed_template_library(&record).unwrap().unwrap();
    assert_eq!(library.digest, identity);
    assert!(library.templates.contains_key("age"));
    // A package whose template identity does not match its bytes is refused, as serve refuses it.
    std::fs::write(package.path().join("selector_manifest.json"), manifest(&"0".repeat(64))).unwrap();
    assert!(super::installed_template_library(&record).is_err());
    // A package built with a schema_version 1 library is refused by name: it must be re-exported.
    let v1 = r#"{"schema_version":1,"template":"age","parent":"Demographics","bit":0,"fields":["subject","age"],"field_types":{"subject":"string","age":"string"},"required_fields":["subject","age"],"variants":{},"projection":{"subject":["subject"],"predicates":[{"predicate":"other_fact","object":"age"}]}}"#;
    std::fs::write(package.path().join("templates/age.json"), v1).unwrap();
    let v1_sha = format!("{:x}", sha2::Sha256::digest(v1.as_bytes()));
    let v1_identity = format!("{:x}", sha2::Sha256::digest(format!("age.json\t{v1_sha}\n").as_bytes()));
    std::fs::write(package.path().join("selector_manifest.json"), serde_json::to_vec(&serde_json::json!({
        "schema_version": 1, "architecture": "arctic-cls-multihead-v1", "template_sha256": v1_identity,
        "head_order": ["categories"], "heads": {"categories": {"kind": "multilabel", "labels": ["age"]}},
        "template_files_sha256": {"age.json": v1_sha},
        "template_identity_format": "filename-tab-sha256-newline-v1"})).unwrap()).unwrap();
    let refusal = super::installed_template_library(&record).err().unwrap();
    assert!(refusal.to_string().contains("schema_version 1"), "{refusal}");
    // A single-selector GLiClass package of contract 1.x is refused by name.
    std::fs::write(package.path().join("selector_manifest.json"), serde_json::to_vec(&serde_json::json!({
        "schema_version": 1, "architecture": "gliclass-template-selector-v1"})).unwrap()).unwrap();
    assert_eq!(text(super::installed_template_library(&record).err().unwrap()),
        fact_extraction_kit_providers::selector_package::GLICLASS_V1_REFUSAL);
    let finders = tempfile::tempdir().unwrap();
    std::fs::create_dir(finders.path().join("templates")).unwrap();
    let conformance = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../packages/kits/FactExtractionKit/Tests/Conformance");
    let templates = conformance.join("template_projection_v2_templates");
    let mut files = serde_json::Map::new();
    let mut lines = String::new();
    for name in ["age.json", "event.json"] {
        let text = std::fs::read(templates.join(name)).unwrap();
        std::fs::write(finders.path().join("templates").join(name), &text).unwrap();
        let sha = format!("{:x}", sha2::Sha256::digest(&text));
        lines += &format!("{name}\t{sha}\n");
        files.insert(name.into(), sha.into());
    }
    let digest = format!("{:x}", sha2::Sha256::digest(lines.as_bytes()));
    std::fs::write(finders.path().join("vocab.txt"), "[PAD]\n[UNK]\n[CLS]\n[SEP]\n").unwrap();
    let finder = |label: &str, text: &str, variant: &str, member: &str| serde_json::json!({"labels": [label],
        "label_texts": {label: text}, "variants": {variant: [member]}});
    let group = |variant: &str, template: &str| serde_json::json!({
        "variants": [{"id": variant, "model": "gliclass"}], "templates": [template], "trusted": {template: variant},
        "cut": {variant: {template: {"byte": 128}}},
        "curves": {"K": 330, "KF": 330, "L_table": {variant: {template: (0..256).collect::<Vec<u16>>()}}}});
    let router = serde_json::to_vec(&serde_json::json!({"schema_version": 1, "ceiling": 10,
        "groups": {"factoid": group("factoid_gliclass_plain", "age"), "fact": group("fact_gliclass_plain", "event")}}))
        .unwrap();
    std::fs::write(finders.path().join("router_config.json"), &router).unwrap();
    std::fs::write(finders.path().join("selector_manifest.json"), serde_json::to_vec(&serde_json::json!({
        "schema_version": 3, "architecture": "kgf-finders-v2", "template_sha256": digest,
        "template_files_sha256": files, "template_identity_format": "filename-tab-sha256-newline-v1",
        "router_config_sha256": format!("{:x}", sha2::Sha256::digest(&router)),
        "finders": {"factoid": finder("age", "age: the stated age of a person in years", "factoid_gliclass_plain", "factoid_gliclass"),
                    "fact": finder("event", "event: a completed personal event or experience", "fact_gliclass_plain", "fact_gliclass")}}))
        .unwrap()).unwrap();
    let tokenizer = std::fs::read(conformance.join("gliclass_tokenizer_v1.json")).unwrap();
    let inputs: Vec<serde_json::Value> = ["input_high", "input_mid", "input_low", "attention_mask", "label_pool"].iter()
        .map(|name| serde_json::json!({"name": name, "dtype": "Float16"})).collect();
    for (member, label) in [("factoid_gliclass", "age"), ("fact_gliclass", "event")] {
        std::fs::create_dir(finders.path().join(member)).unwrap();
        std::fs::write(finders.path().join(member).join("member_manifest.json"), serde_json::to_vec(&serde_json::json!({
            "schema_version": 2, "architecture": "gliclass-finder-member-v1", "runtime": "gliclass-onnx",
            "labels": [label], "max_labels": 1, "sequence_length": 1088, "temperature": 1.0,
            "class_token_pooling": "first", "inputs": inputs,
            "id_split": {"base": 64, "inputs": ["input_high", "input_mid", "input_low"], "dtype": "Float16"}}))
            .unwrap()).unwrap();
        std::fs::write(finders.path().join(member).join("tokenizer.json"), &tokenizer).unwrap();
        std::fs::write(finders.path().join(member).join("model.onnx"), b"").unwrap();
    }
    write(serde_json::json!({"fact_extraction": {"selector_package": finders.path()}}));
    let library = super::installed_template_library(&record).unwrap().unwrap();
    assert_eq!(library.digest, digest);
    assert_eq!(library.templates.keys().collect::<Vec<_>>(), ["age", "event"]);
}
