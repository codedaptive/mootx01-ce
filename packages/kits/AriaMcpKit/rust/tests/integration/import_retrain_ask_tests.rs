use std::sync::{Arc, Mutex};

use aria_mcp::estate_registry::{EstateStorageBackend, OpenEstate};
use aria_mcp::interface_tools::import_json_seed;
use genius_locus_kit::{brain::duty_queue::DutyKind, coordinator::ServeTransport, EncodeSpeed, EstateCoordinator};
use uuid::Uuid;

use crate::fact_pass_fixtures::{provision, NOW};
use crate::scratch::ScratchDir;

macro_rules! import_retrain_cases {
    ($( $name:ident: ($reimport:expr, $expected_enqueue:expr, $expected_jobs:expr) ),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                let (coord, handle, store, _) = provision();
                coord.set_serve_transport(&handle, ServeTransport::Resident);
                let open = OpenEstate {
                    coord: Arc::new(Mutex::new(coord)),
                    handle,
                    estate_id: Uuid::from_bytes(handle.estate_uuid),
                    estate_name: "Fact Pass Estate".to_string(),
                    store,
                    backend: EstateStorageBackend::InMemory,
                };
                let scratch = ScratchDir::new(stringify!($name));
                let seed = scratch.join("seed.json");
                std::fs::write(&seed, r#"{"format_version":1,"name":"retrain","records":[{"id":"alpha","content":"alpha project notes","event_time":"2026-01-01T09:00:00Z","room":"research"}]}"#).unwrap();
                if $reimport {
                    let first = import_json_seed(&open, &seed, None, EncodeSpeed::Foreground, NOW).unwrap();
                    assert_eq!(first.enqueued_for_encode, 1);
                    let mut coord = open.coord.lock().unwrap();
                    coord.await_encode_drain(&handle).unwrap();
                    let jobs = coord.claim_duty_jobs(&handle, DutyKind::RetrainBasis, NOW).unwrap();
                    assert_eq!(jobs.len(), 1);
                    for job in jobs {
                        coord.complete_duty_job(&handle, &job, true);
                    }
                }
                let receipt = import_json_seed(&open, &seed, None, EncodeSpeed::Foreground, NOW).unwrap();
                assert_eq!(receipt.enqueued_for_encode, $expected_enqueue);
                assert!(receipt.enqueued_for_encode < EstateCoordinator::reindex_max_jobs_cap());
                let jobs = open.coord.lock().unwrap().claim_duty_jobs(&handle, DutyKind::RetrainBasis, NOW).unwrap();
                assert_eq!(jobs.len(), $expected_jobs);
            }
        )+
    };
}

import_retrain_cases! {
    fresh_json_import_queues_one_retrain: (false, 1, 1),
    unchanged_json_reimport_queues_no_retrain: (true, 0, 0),
}
