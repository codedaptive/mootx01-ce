// codechi:test rit
use super::test_support::{Allow, FixedClock};
use super::EstateV2MemoryService;
use crate::test_scratch::ScratchDir;
use crate::{estate_posture::EstatePosture, estate_registry::EstateRegistry};
use crate::sensitivity_grant_ledger::SensitivityGrantLedger;
use crate::surfaced_recall_ledger::SurfacedRecallLedger;
use crate::v2::core_memory::{execute_memory_get, V2CoreMemoryDependencies, V2CoreMemoryService, V2FileMemoryRequest, V2MemoryDepth, V2MemoryGetRequest, V2MemoryOperationContext};
use crate::v2::operation::V2OperationEffect;
use crate::v2::render::V2ResultMeta;
use context_distill_lib::complete_content::ReferenceExpansionLimits;
use locus_kit::drawer_store::DrawerStore;
use moot_product_identity::settings::ProductSettings;
use uuid::Uuid;

#[test]
fn canonical_reference_reads_swift_uppercase_storage_only_when_provenance_is_visible() {
    let scratch = ScratchDir::new("aria-v2-swift-uuid");
    genius_locus_kit::EstateCatalog::set_configuration_directory_override(Some(scratch.path().to_path_buf()));
    std::fs::create_dir_all(scratch.path()).expect("create private SQLite test directory");
    let path = scratch.join("estate.sqlite");
    let registry = EstateRegistry::new_sqlite(path.to_str().expect("UTF-8 path"), "test-owner")
        .expect("open SQLite estate");
    let service = EstateV2MemoryService::new(&registry, EstatePosture::Frozen);
    let context = V2MemoryOperationContext {
        estate_id: None,
        caller_identity: "test".to_owned(),
        now_millis: 1_700_000_000_000,
        sensitivity_ceiling: None,
        grant_id: None,
    };
    // Capture once to obtain a real room parent, then inject an uppercase
    // persisted drawer id (as a Swift-written estate stores it) while v2's
    // fetch reference is the UUID crate's lowercase canonical spelling.
    // This stays a bounded by-id lookup, never a scan.
    let seed = service.file_memory(&context, &V2FileMemoryRequest {
        estate_id: None,
        content: "seed parent".to_owned(),
        subject: "seed".to_owned(),
        location: "Lab".to_owned(),
        wing: Some("Lab".to_owned()),
        sensitivity: None,
        exportability: None,
        kind: None,
        event_time: None,
        impatient: false,
    }).expect("seed capture");
    let seed_drawer = registry.default.store.get_drawer(&seed.memory_id.to_string())
        .expect("read seed").expect("seed exists");

    // Capture takes only declared tiers, so these are the declared
    // persisted raws; the undeclared case is
    // undeclared_raw_provenance_is_refused_where_normal_and_elevated_are_admitted,
    // which writes its raw into the SQLite row past the gate.
    for (raw, expected_visible) in [(0_i64, true), (16, true), (32, false), (48, false)] {
        let memory_id = Uuid::new_v4();
        let mut swift_drawer = seed_drawer.clone();
        swift_drawer.id = memory_id.to_string().to_uppercase();
        swift_drawer.lineage_id = Uuid::new_v4();
        swift_drawer.content = format!("Swift uppercase persisted raw-{raw}");
        swift_drawer.provenance = raw << 30;
        registry.default.store.add_drawer(&swift_drawer, context.now_millis)
            .expect("insert Swift-shaped drawer");

        let rows = service.get_memories(&context, &V2MemoryGetRequest {
            estate_id: None,
            memory_ids: vec![memory_id],
            depth: V2MemoryDepth::Full,
        }).expect("bounded v2 fetch");
        assert_eq!(rows.len(), if expected_visible { 1 } else { 0 }, "raw provenance {raw}");
        if expected_visible {
            assert_eq!(rows[0].memory_id, memory_id);
        }
    }

    let numeric_id = Uuid::parse_str("00000000-0000-4000-8000-000000000001").expect("numeric UUID");
    let mut numeric_drawer = seed_drawer.clone();
    numeric_drawer.id = numeric_id.to_string().to_uppercase();
    numeric_drawer.lineage_id = Uuid::new_v4();
    numeric_drawer.content = "Swift numeric-only persisted UUID".to_owned();
    numeric_drawer.provenance = 0;
    registry.default.store.add_drawer(&numeric_drawer, context.now_millis)
        .expect("insert numeric Swift-shaped drawer");

    let collision_id = Uuid::parse_str("aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa").expect("case-collision UUID");
    for spelling in [collision_id.to_string(), collision_id.to_string().to_uppercase()] {
        let mut collision_drawer = seed_drawer.clone();
        collision_drawer.id = spelling;
        collision_drawer.lineage_id = Uuid::new_v4();
        collision_drawer.content = format!("case-collision {}", Uuid::new_v4());
        collision_drawer.provenance = 0;
        registry.default.store.add_drawer(&collision_drawer, context.now_millis)
            .expect("insert case-collision drawer");
    }

    let authorization = Allow;
    let clock = FixedClock;
    let sensitivity_ledger = SensitivityGrantLedger::new();
    let surfaced_recall_ledger = SurfacedRecallLedger::new();
    let dependencies = V2CoreMemoryDependencies {
        service: &service,
        authorization: &authorization,
        clock: &clock,
        reference_expansion_limits: ReferenceExpansionLimits::from_settings(&ProductSettings::default()),
        sensitivity_ledger: &sensitivity_ledger,
        surfaced_recall_ledger: &surfaced_recall_ledger,
        caller_identity: "test",
        meta: V2ResultMeta::incomplete("test", "digest", V2OperationEffect::Read),
    };
    let numeric = execute_memory_get(V2MemoryGetRequest {
        estate_id: None,
        memory_ids: vec![numeric_id],
        depth: V2MemoryDepth::Full,
    }, &dependencies).expect("public numeric UUID fetch");
    assert_eq!(numeric["structuredContent"]["data"]["memories"].as_array().expect("memories").len(), 1);
    let canonical_numeric = numeric_id.to_string();
    assert_eq!(numeric["structuredContent"]["data"]["memories"][0]["memory_id"].as_str(), Some(canonical_numeric.as_str()));

    let collision = execute_memory_get(V2MemoryGetRequest {
        estate_id: None,
        memory_ids: vec![collision_id],
        depth: V2MemoryDepth::Full,
    }, &dependencies).expect("public collision fetch");
    assert_eq!(collision["structuredContent"]["error"]["code"], "memory_not_found");
    drop(service);
    drop(registry);
}

/// Twin of the Swift test of the same name. The get path admits a drawer by
/// LocusKit's fail-closed decode of its provenance: raws 0 (Normal) and 16
/// (Elevated) are returned; the undeclared raw 8 decodes to Secret and is
/// refused exactly as an absent memory is.
#[test]
fn undeclared_raw_provenance_is_refused_where_normal_and_elevated_are_admitted() {
    let scratch = ScratchDir::new("aria-v2-undeclared-provenance");
    genius_locus_kit::EstateCatalog::set_configuration_directory_override(Some(scratch.path().to_path_buf()));
    let path = scratch.join("estate.sqlite");
    let registry = EstateRegistry::new_sqlite(path.to_str().expect("UTF-8 path"), "test-owner")
        .expect("open SQLite estate");
    let service = EstateV2MemoryService::new(&registry, EstatePosture::Frozen);
    let context = V2MemoryOperationContext {
        estate_id: None,
        caller_identity: "test".to_owned(),
        now_millis: 1_700_000_000_000,
        sensitivity_ceiling: None,
        grant_id: None,
    };
    for (raw, expected_visible) in [(0_i64, true), (16, true), (8, false)] {
        let memory_id = service.file_memory(&context, &V2FileMemoryRequest {
            estate_id: None,
            content: format!("provenance raw {raw}"),
            subject: format!("raw {raw}"),
            location: "Lab".to_owned(),
            wing: Some("Lab".to_owned()),
            sensitivity: None,
            exportability: None,
            kind: None,
            event_time: None,
            impatient: false,
        }).expect("capture").memory_id;
        // Capture takes only declared tiers, so an undeclared raw cannot be
        // captured; it is written into bits 30-35 of the stored row directly.
        let conn = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::default())
            .expect("SQLite initialization refused for the estate file")
            .expect("open the estate file");
        let changed = conn.execute(
            "UPDATE drawers SET provenance = (provenance & ~(63 << 30)) | (?1 << 30) WHERE lower(id) = ?2",
            rusqlite::params![raw, memory_id.to_string()],
        ).expect("set the raw provenance sensitivity");
        assert_eq!(changed, 1, "the setup must reach exactly the captured drawer");
        drop(conn);

        let rows = service.get_memories(&context, &V2MemoryGetRequest {
            estate_id: None,
            memory_ids: vec![memory_id],
            depth: V2MemoryDepth::Full,
        }).expect("bounded v2 fetch");
        let returned: Vec<Uuid> = rows.iter().map(|row| row.memory_id).collect();
        let expected = if expected_visible { vec![memory_id] } else { Vec::new() };
        assert_eq!(returned, expected, "raw provenance {raw}");
    }
    drop(service);
    drop(registry);
}
