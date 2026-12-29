use std::sync::{Arc, Mutex};

use genius_locus_kit::{brain::duty_queue::DutyKind, coordinator::ServeTransport, EncodeSpeed};
use persistence_kit::inmemory::InMemoryStorage;
use uuid::Uuid;
use vault_kit::{json_import_bridge::JsonImportBridge, palace_bridge::PalaceBridge, DrawerMapping, ObsidianAdapter, VaultBridge};

use super::vault_import_fact_pass::support::{estate_with_an_owed_fact, import, one_note_vault, NOW};

macro_rules! vault_import_cases {
    ($( $name:ident: ($reimport:expr, $resident:expr, $queued:expr) ),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                let (coord, handle) = estate_with_an_owed_fact(Arc::new(
                    InMemoryStorage::with_estate(Uuid::new_v4()),
                ));
                let coord = Arc::new(Mutex::new(coord));
                let vault = one_note_vault(stringify!($name));
                if $reimport {
                    import(&coord, &handle, vault.path());
                    coord.lock().unwrap().await_encode_drain(&handle).unwrap();
                }
                if $resident {
                    coord.lock().unwrap().set_serve_transport(&handle, ServeTransport::Resident);
                }
                let report = VaultBridge::new(Arc::clone(&coord), Box::new(ObsidianAdapter::new()), DrawerMapping::default())
                    .import_vault(vault.path(), &handle, NOW, None, EncodeSpeed::Foreground).unwrap();
                if $reimport {
                    assert_eq!(report.enqueued_for_encode, 0);
                }
                let jobs = coord.lock().unwrap()
                    .claim_duty_jobs(&handle, DutyKind::RetrainBasis, NOW).unwrap();
                assert_eq!(!jobs.is_empty(), $queued);
            }
        )+
    };
}

vault_import_cases! {
    vault_import_queues_retrain_for_resident: (false, true, true),
    vault_import_does_not_queue_retrain_for_stdio: (false, false, false),
    unchanged_vault_reimport_does_not_queue_retrain: (true, true, false),
}

macro_rules! json_import_cases {
    ($( $name:ident: ($reimport:expr, $transport:expr, $expected_enqueue:expr, $queued:expr) ),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                let (coord, handle) = estate_with_an_owed_fact(Arc::new(
                    InMemoryStorage::with_estate(Uuid::new_v4()),
                ));
                let coord = Arc::new(Mutex::new(coord));
                let seed = crate::common::TempPath::file(stringify!($name), "json");
                std::fs::write(seed.path(), r#"{"format_version":1,"name":"retrain","records":[{"id":"alpha","content":"alpha project notes","event_time":"2026-01-01T09:00:00Z","room":"research"}]}"#).unwrap();
                let mut bridge = JsonImportBridge::new(Arc::clone(&coord));
                if $reimport {
                    bridge.import_seed(seed.path(), &handle, None, NOW, None, EncodeSpeed::Foreground).unwrap();
                    coord.lock().unwrap().await_encode_drain(&handle).unwrap();
                }
                coord.lock().unwrap().set_serve_transport(&handle, $transport);
                let report = bridge.import_seed(seed.path(), &handle, None, NOW, None, EncodeSpeed::Foreground).unwrap();
                assert_eq!(report.enqueued_for_encode, $expected_enqueue);
                let jobs = coord.lock().unwrap()
                    .claim_duty_jobs(&handle, DutyKind::RetrainBasis, NOW).unwrap();
                assert_eq!(!jobs.is_empty(), $queued);
            }
        )+
    };
}

json_import_cases! {
    fresh_json_import_queues_retrain_for_resident: (false, ServeTransport::Resident, 1, true),
    fresh_json_import_does_not_queue_retrain_for_stdio: (false, ServeTransport::Stdio, 1, false),
    unchanged_json_reimport_does_not_queue_retrain: (true, ServeTransport::Resident, 0, false),
}

macro_rules! palace_import_cases {
    ($( $name:ident: ($reimport:expr, $transport:expr, $expected_enqueue:expr, $queued:expr) ),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                let (coord, handle) = estate_with_an_owed_fact(Arc::new(
                    InMemoryStorage::with_estate(Uuid::new_v4()),
                ));
                let coord = Arc::new(Mutex::new(coord));
                let palace = crate::palace_reimport_support::fixture_palace_root();
                let mut bridge = PalaceBridge::new(Arc::clone(&coord));
                if $reimport {
                    bridge.import_palace(&palace, &handle, NOW, None, EncodeSpeed::Foreground).unwrap();
                    coord.lock().unwrap().await_encode_drain(&handle).unwrap();
                }
                coord.lock().unwrap().set_serve_transport(&handle, $transport);
                let report = bridge.import_palace(&palace, &handle, NOW, None, EncodeSpeed::Foreground).unwrap();
                assert_eq!(report.enqueued_for_encode, $expected_enqueue);
                let jobs = coord.lock().unwrap()
                    .claim_duty_jobs(&handle, DutyKind::RetrainBasis, NOW).unwrap();
                assert_eq!(!jobs.is_empty(), $queued);
            }
        )+
    };
}

palace_import_cases! {
    palace_import_queues_retrain_for_resident: (false, ServeTransport::Resident, 7, true),
    palace_import_does_not_queue_retrain_for_stdio: (false, ServeTransport::Stdio, 7, false),
    unchanged_palace_reimport_does_not_queue_retrain: (true, ServeTransport::Resident, 0, false),
}
