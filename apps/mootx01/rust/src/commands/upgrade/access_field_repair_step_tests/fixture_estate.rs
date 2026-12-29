// codechi:test rit
// One function of 196 lines, kept whole under the small-files conversion's no-logic-change rule.

use super::*;

#[test]
fn the_access_field_repair_maps_undeclared_values_up_once_on_a_fixture_estate() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("estate.sqlite");
    let source_id;
    let corrupt_id;
    let unset_id;
    let lower_id;
    {
        let estate = crate::commands::preference::open_estate(&path).unwrap();
        let frame = locus_kit::frames::CaptureFrame::new("Jacke works at Kohler.", CaptureChannel::Typed, "fixtures",
            locus_kit::estate_types::LatticeAnchor::udc("004"), "fixture", "fixture-model");
        source_id = estate.coordinator.capture(&estate.handle, frame, 1_790_000_000_000).unwrap().id;
        let second = locus_kit::frames::CaptureFrame::new("Maya lives in Lyon.", CaptureChannel::Typed, "fixtures",
            locus_kit::estate_types::LatticeAnchor::udc("004"), "fixture", "fixture-model");
        corrupt_id = estate.coordinator.capture(&estate.handle, second, 1_790_000_000_000).unwrap().id;
        let third = locus_kit::frames::CaptureFrame::new("Lyon is in France.", CaptureChannel::Typed, "fixtures",
            locus_kit::estate_types::LatticeAnchor::udc("004"), "fixture", "fixture-model");
        unset_id = estate.coordinator.capture(&estate.handle, third, 1_790_000_000_000).unwrap().id;
        let fourth = locus_kit::frames::CaptureFrame::new("Kohler is in Wisconsin.", CaptureChannel::Typed, "fixtures",
            locus_kit::estate_types::LatticeAnchor::udc("004"), "fixture", "fixture-model");
        lower_id = estate.coordinator.capture(&estate.handle, fourth, 1_790_000_000_000).unwrap().id;
        use locus_kit::drawer_store::DrawerStore;
        let store = locus_kit::drawer_store_sqlite::SqliteDrawerStore::from_path(&path.display().to_string(),
            1_790_000_000_000, None, 5.0).unwrap();
        store.add_kg_fact(&locus_kit::kg_fact::KGFact::new(FACT.into(), "Jacke".into(), "works at".into(),
            "Kohler".into(), source_id.clone(), 1_790_000_000_000)).unwrap();
        store.add_kg_fact(&locus_kit::kg_fact::KGFact::new(I22_FACT.into(), "Jacke".into(), "knows".into(),
            "Maya".into(), source_id.clone(), 1_790_000_000_000)).unwrap();
        store.add_kg_fact(&locus_kit::kg_fact::KGFact::new(ACCEPTED_FACT.into(), "Lyon".into(), "is in".into(),
            "France".into(), source_id.clone(), 1_790_000_000_000)).unwrap();
        store.add_tunnel(&locus_kit::tunnel::Tunnel::new(TUNNEL.into(), "w".into(), "r".into(), "w".into(),
            "r2".into(), "references".into(), "fixture".into(), 1_790_000_000_000)).unwrap();
    }
    let drawer_bits = stored(&path, "drawers", &source_id);
    let corrupt_bits = stored(&path, "drawers", &corrupt_id);
    let undeclared = [
        ("drawers", source_id.clone(), (drawer_bits & !(63 << 6)) | 8 << 6),
        ("drawers", corrupt_id.clone(), (corrupt_bits & !(63 << 6)) | 8 << 6),
        ("kg_facts", I22_FACT.to_string(), 48 << 6 | 32 << 12),
        ("kg_facts", FACT.to_string(), 17 << 6 | 9 << 18),
        ("tunnels", TUNNEL.to_string(), 40 << 6 | 32 << 12),
        ("kg_facts", ACCEPTED_FACT.to_string(), ACCEPTED_UNDECLARED),
    ];
    let unset_lineage = |storage: &persistence_kit::sqlite::SqliteStorage| {
        storage.row_store().update("drawers", std::collections::BTreeMap::from([
                ("lineageID".to_string(), TypedValue::Text(String::new())),
                ("content_fingerprint".to_string(), TypedValue::Blob(vec![0; 32])),
            ]),
            &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(unset_id.clone()))).unwrap();
    };
    let lowercase_print = {
        use locus_kit::drawer_store::DrawerStore;
        let drawer = locus_kit::drawer_store_sqlite::SqliteDrawerStore::from_path(&path.display().to_string(),
            1_800_000_000_000, None, 5.0).unwrap().get_drawer(&lower_id).unwrap().unwrap();
        let storage = sqlite(&path);
        locus_kit::schema::open_current(&storage, false).unwrap();
        let (uuid, _) = locus_kit::fact_source_regrade::estate_identity(storage.row_store().as_ref()).unwrap();
        let _ = storage.close();
        assert_ne!(uuid.to_string(), locus_kit::drawer_fingerprint::uuid_text(&uuid), "the fixture estate UUID carries hex letters");
        locus_kit::drawer_fingerprint::EstateFingerprintFamilies::new(uuid.to_string()).fingerprint(&drawer).wire_bytes().to_vec()
    };
    let lowercase_fingerprint = |storage: &persistence_kit::sqlite::SqliteStorage| {
        storage.row_store().update("drawers", std::collections::BTreeMap::from([
                ("content_fingerprint".to_string(), TypedValue::Blob(lowercase_print.clone())),
            ]),
            &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(lower_id.clone()))).unwrap();
    };
    {
        let storage = sqlite(&path);
        locus_kit::schema::open_current(&storage, false).unwrap();
        for (table, id, adjective) in &undeclared {
            storage.row_store().update(table,
                std::collections::BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Bitmap(*adjective))]),
                &StoragePredicate::Eq(Column::new(*table, "id"), TypedValue::Text(id.clone()))).unwrap();
        }
        storage.row_store().update("drawers",
            std::collections::BTreeMap::from([("lineageID".to_string(), TypedValue::Text("not-a-uuid".into()))]),
            &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(corrupt_id.clone()))).unwrap();
        unset_lineage(&storage);
        lowercase_fingerprint(&storage);
        let _ = storage.close();
    }
    let unset_bits = stored(&path, "drawers", &unset_id);
    let lower_bits = stored(&path, "drawers", &lower_id);
    let corrupt_print = stored_print(&path, &corrupt_id);
    assert!(corrupt_print.is_some(), "the undecodable drawer holds a stored fingerprint to keep");

    assert!(fact_source_regrade_repair_in(&sqlite(&path), &mint_schema_upgrade_admission(), 1_800_000_000_000).is_ok());
    let drawer = stored(&path, "drawers", &source_id);
    assert_eq!(drawer >> 6 & 63, 16, "8 maps up to elevated");
    assert_eq!(drawer & !(63 << 6), drawer_bits & !(63 << 6), "every other drawer bit kept");
    assert_eq!(stored(&path, "drawers", &corrupt_id) >> 6 & 63, 16, "a drawer whose lineage does not decode is still repaired");
    assert_eq!(stored_print(&path, &corrupt_id), corrupt_print,
        "a drawer that does not decode keeps its stored fingerprint through the repair and the refresh");
    let i22_fact = stored(&path, "kg_facts", I22_FACT);
    assert_eq!((i22_fact >> 6 & 63, i22_fact >> 12 & 63), (48, 0), "a declared secret and public fact is written private");
    let fact = stored(&path, "kg_facts", FACT);
    assert_eq!(fact >> 6 & 63, 32, "17 maps up to restricted");
    assert_eq!(fact >> 18 & 63, 6, "trust 9 maps to ambient");
    let tunnel = stored(&path, "tunnels", TUNNEL);
    assert_eq!(tunnel >> 6 & 63, 48, "40 maps up to secret");
    assert_eq!(tunnel >> 12 & 63, 0, "a tunnel made secret and public is written private (p2 ruling R-TI A)");
    let accepted = stored(&path, "kg_facts", ACCEPTED_FACT);
    assert_eq!((accepted & 63, accepted >> 6 & 63), (substrate_types::RowState::Accepted as i64, 32),
        "the accepted fact is written restricted, into the forbidden combination it is counted for");
    let (stored_print, row_print) = fingerprints(&path, &source_id);
    assert_eq!(stored_print, Some(row_print), "the stored fingerprint is the repaired row's");
    assert_eq!(stored(&path, "drawers", &unset_id), unset_bits, "the unset-lineage drawer's access is untouched");
    let (stored_print, row_print) = fingerprints(&path, &unset_id);
    assert_eq!(stored_print, Some(row_print), "the unset-lineage drawer's stored fingerprint is its row's");
    assert!(repair_events(&path, &unset_id).is_empty(), "a fingerprint refresh writes no access event");
    assert_eq!(stored(&path, "drawers", &lower_id), lower_bits, "the lowercase-hashed drawer's access is untouched");
    let (stored_print, row_print) = fingerprints(&path, &lower_id);
    assert_eq!(stored_print, Some(row_print), "the lowercase-hashed drawer's stored fingerprint is its row's, uppercase");
    assert!(repair_events(&path, &lower_id).is_empty(), "a fingerprint refresh writes no access event");
    for (table, id, adjective) in &undeclared {
        let events = repair_events(&path, id);
        assert_eq!(events.len(), 1, "{table}: one repair event");
        assert_eq!(events[0].0, Some(*adjective), "{table}: the event records the stored bitmap");
        assert_eq!(events[0].1, locus_kit::access_field_repair::ACTOR);
        assert_eq!(events[0].2.as_deref(), Some(locus_kit::access_field_repair::reason(*adjective, table).as_str()));
    }

    assert!(fact_source_regrade_repair_in(&sqlite(&path), &mint_schema_upgrade_admission(), 1_800_000_000_000).is_ok());
    assert_eq!(stored(&path, "drawers", &source_id), drawer);
    assert_eq!(stored(&path, "kg_facts", FACT), fact);
    assert_eq!(stored(&path, "tunnels", TUNNEL), tunnel);
    for (table, id, _) in &undeclared {
        assert_eq!(repair_events(&path, id).len(), 1, "{table}: no second event");
    }

    {
        let storage = sqlite(&path);
        locus_kit::schema::open_current(&storage, false).unwrap();
        for (table, id, adjective) in &undeclared {
            storage.row_store().update(table,
                std::collections::BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Bitmap(*adjective))]),
                &StoragePredicate::Eq(Column::new(*table, "id"), TypedValue::Text(id.clone()))).unwrap();
        }
        unset_lineage(&storage);
        lowercase_fingerprint(&storage);
        let counts = locus_kit_schema_migrations::repair_locus_kit_access_fields(
            &storage, Some(&mint_schema_upgrade_admission()), 1_800_000_000_000).unwrap();
        assert_eq!(counts, locus_kit::access_field_repair::Counts {
            drawers: 2, kg_facts: 3, tunnels: 1, forbidden_combinations: 1 });
        assert_eq!(access_field_repair_lines(&counts), vec![
            "  ✓ access-field repair: 2 drawer(s), 3 fact(s) and 1 tunnel(s) written to the next stricter declared, fileable access".to_string(),
            "  · forbidden combinations: 1 repaired row(s) now fail one (an accepted row above elevated, say) or carry an undeclared state; a row that fails one has its next gated edit refused until its state moves".to_string(),
        ]);
        let refreshed = locus_kit::drawer_fingerprint_refresh::backfill(&storage).unwrap();
        assert_eq!(refreshed, 2, "the unset-lineage and the lowercase-hashed drawer");
        assert_eq!(fingerprint_refresh_line(refreshed),
            "  ✓ drawer fingerprints: 2 rewritten to the one the row hashes to");
        let second = locus_kit_schema_migrations::repair_locus_kit_access_fields(
            &storage, Some(&mint_schema_upgrade_admission()), 1_800_000_000_000).unwrap();
        assert_eq!(second, locus_kit::access_field_repair::Counts {
            drawers: 0, kg_facts: 0, tunnels: 0, forbidden_combinations: 0 }, "a second run writes nothing");
        assert_eq!(access_field_repair_lines(&second), vec![
            "  ✓ access fields: every sensitivity and trust value is declared, none secret and public".to_string(),
        ]);
        assert_eq!(locus_kit::drawer_fingerprint_refresh::backfill(&storage).unwrap(), 0, "a second run writes nothing");
        assert_eq!(fingerprint_refresh_line(0),
            "  ✓ drawer fingerprints: every stored fingerprint is the one its row hashes to");
        let _ = storage.close();
    }
}
