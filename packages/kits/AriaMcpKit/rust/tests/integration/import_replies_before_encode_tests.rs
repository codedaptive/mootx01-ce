use std::{collections::BTreeMap, sync::{mpsc, Arc}, time::Duration};

use aria_mcp::{
    estate_registry::{EstateOpening, EstateRegistry},
    v2::{data_mobility::{V2DataMobilityAdmission, V2DataMobilityLower, V2PalaceImportRequest, V2VaultReconcileRequest},
         data_mobility_lower::DirectDataMobilityLower},
};
use corpus_kit::encoder::{EncoderError, EncoderModelSpec, SpanEncoder};
use locus_kit::kg_fact::KGFactOrigin;
use vault_kit::VaultExportManifest;

use crate::{fact_pass_fixtures::{spec, vector, NOW}, scratch::ScratchDir};

struct Encoder(EncoderModelSpec);

impl SpanEncoder for Encoder {
    fn spec(&self) -> &EncoderModelSpec { &self.0 }
    fn encode_query(&self, text: &str) -> Result<Vec<f32>, EncoderError> { Ok(vector(text)) }
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        Ok(spans.iter().map(|text| vector(text)).collect())
    }
}

#[test]
fn palace_import_replies_before_encode_and_starts_fact_pass() {
    let scratch = ScratchDir::new("palace-reply-before-encode");
    let registry = Arc::new(EstateRegistry::new_sqlite_with(
        scratch.join("estate.sqlite").to_str().unwrap(), "import-test", EstateOpening::TRANSIENT,
        persistence_kit::EstateEncryptionConfig::plaintext(),
    ).unwrap());
    let handle = registry.default.handle;
    let (gate, corpus) = {
        let mut coord = registry.coord.lock().unwrap();
        coord.add_kg_fact_with_id_and_origin(&handle, "owed-fact", "alpha project", "is owned by",
            "the beta team", "", &KGFactOrigin::default(), NOW).unwrap();
        assert_eq!(coord.estate_for(&handle).unwrap().count_fact_vector_debt().unwrap(), 1);
        coord.register_span_encoder(&handle, Arc::new(Encoder(spec())));
        (coord.foreground_gate(), coord.corpus_for(&handle).unwrap())
    };
    let ticket = gate.enter();
    let (send, receive) = mpsc::channel();
    let worker_registry = Arc::clone(&registry);
    std::thread::spawn(move || {
        let admission = V2DataMobilityAdmission { estate_id: worker_registry.default.estate_id,
            estate_handle: handle, caller_binding: "test".into(), authorization_generation: "test".into(), now_millis: NOW };
        let request = V2PalaceImportRequest {
            palace_path: concat!(env!("CARGO_MANIFEST_DIR"), "/../../VaultKit/Tests/VaultKitTests/Fixtures/mempalace").into(),
            mode: None, estate_id: None, topics: "cycle".into(),
        };
        send.send(DirectDataMobilityLower::new(&worker_registry).palace_import(&admission, &request)).unwrap();
    });
    let receipt = receive.recv_timeout(Duration::from_secs(60)).expect("palace import waited for encode").unwrap();
    assert_eq!(receipt.enqueued_for_encode, 7);
    assert_eq!(corpus.ingest_queue_depth().unwrap(), (7, 0));
    drop(ticket);
    let pass = registry.coord.lock().unwrap().take_fact_vector_pass_thread(&handle);
    if let Some(pass) = pass { pass.join().unwrap(); }
    let coord = registry.coord.lock().unwrap();
    assert_eq!(coord.estate_for(&handle).unwrap().count_fact_vector_debt().unwrap(), 0);
    assert_eq!(receipt.enqueued_for_encode, 7);
}

#[test]
fn vault_reconcile_apply_replies_before_encode() {
    let scratch = ScratchDir::new("reconcile-reply-before-encode");
    let vault = scratch.join("vault");
    std::fs::create_dir_all(&vault).unwrap();
    VaultExportManifest::merge(&BTreeMap::new(), 0, &vault).unwrap();
    std::fs::write(vault.join("Fresh.md"), "# Fresh\n\nA new note.\n").unwrap();
    let registry = Arc::new(EstateRegistry::new_sqlite_with(
        scratch.join("estate.sqlite").to_str().unwrap(), "import-test", EstateOpening::TRANSIENT,
        persistence_kit::EstateEncryptionConfig::plaintext(),
    ).unwrap());
    let handle = registry.default.handle;
    let (gate, corpus) = {
        let coord = registry.coord.lock().unwrap();
        (coord.foreground_gate(), coord.corpus_for(&handle).unwrap())
    };
    let ticket = gate.enter();
    let (send, receive) = mpsc::channel();
    let worker_registry = Arc::clone(&registry);
    std::thread::spawn(move || {
        let admission = V2DataMobilityAdmission { estate_id: worker_registry.default.estate_id,
            estate_handle: handle, caller_binding: "test".into(), authorization_generation: "test".into(), now_millis: NOW };
        let request = V2VaultReconcileRequest { vault_path: vault.to_str().unwrap().into(), apply: Some(true), estate_id: None };
        send.send(DirectDataMobilityLower::new(&worker_registry).vault_reconcile(&admission, &request)).unwrap();
    });
    let receipt = receive.recv_timeout(Duration::from_secs(60)).expect("reconcile waited for encode").unwrap();
    assert_eq!(receipt.added, ["Fresh.md"]);
    assert_eq!(receipt.import_report.unwrap().drawers_written, 1);
    assert_eq!(corpus.ingest_queue_depth().unwrap(), (1, 0));
    drop(ticket);
}
