// codechi:test zit
//! A synced bit 31 survives every operational-bitmap writer.
use super::*;

// ----------------------------------------------------------------
// Every writer that reads a drawer's operational_bitmap and writes it back
// reads inside the transaction that writes, so a bit 31 a peer set before
// that transaction opened survives (LOCUSKIT_SPEC § operationalBitmap bit
// 31: everAccepted).
// ----------------------------------------------------------------

#[test]
fn a_synced_bit_31_survives_each_flag_writer() {
    let writers: [FlagWriter; 5] = [
        ("set_facts_extracted_at", DrawerFeatureFlags::FACTS_EXTRACTED, true,
            |s, id| { s.set_facts_extracted_at(id, NOW).unwrap(); }),
        ("set_facts_extracted_if_content_matches", DrawerFeatureFlags::FACTS_EXTRACTED, true, |s, id| {
            let content = s.get_drawer(id).unwrap().unwrap().content;
            assert_eq!(s.set_facts_extracted_if_content_matches(id, &content, NOW).unwrap(), 1);
        }),
        ("set_span_indexed_at", DrawerFeatureFlags::SPAN_INDEXED, true, |s, id| { s.set_span_indexed_at(id, NOW).unwrap(); }),
        ("set_anomalous_flag(true)", DrawerFeatureFlags::IS_ANOMALOUS, true,
            |s, id| { s.set_anomalous_flag(id, true, NOW).unwrap(); }),
        ("set_anomalous_flag(false)", DrawerFeatureFlags::IS_ANOMALOUS, false,
            |s, id| { s.set_anomalous_flag(id, false, NOW).unwrap(); }),
    ];
    for (writer, bit, sets, write) in writers {
        let (inner, racing, store, ids) = raced_store(1);
        // A clear needs the bit on first, written with no race staged.
        if !sets { store.set_anomalous_flag(&ids[0], true, NOW).unwrap(); }
        stage_peer_mark(inner.as_ref(), &racing, &ids[0]);
        write(&store, &ids[0]);
        assert_mark_survives(inner.as_ref(), &racing, &ids[0], writer);
        assert_eq!(stored_operational(inner.as_ref(), &ids[0]) & bit != 0, sets, "{writer}: its own bit");
    }
}

#[test]
fn a_synced_bit_31_survives_consolidation_and_fold_in() {
    let (inner, racing, store, ids) = raced_store(4);
    let lineage = Uuid::new_v4();
    let vague = |label: &str| {
        let mut drawer = Drawer::new(Uuid::new_v4().to_string(), format!("vague summary {label}"),
            &Uuid::new_v4().to_string(), "alice", NOW, "test-v1");
        drawer.udc_code = "001".to_string();
        drawer.operational_bitmap = DrawerFeatureFlags::IS_VAGUE;
        drawer.lineage_id = lineage;
        drawer
    };
    let v1 = vague("v1");
    let first: Vec<&str> = ids[..3].iter().map(String::as_str).collect();
    stage_peer_mark(inner.as_ref(), &racing, &ids[1]);
    store.consolidate_transactionally(&v1, &first, "alice", NOW + 10).unwrap();
    assert_mark_survives(inner.as_ref(), &racing, &ids[1], "consolidate_transactionally");
    assert_ne!(stored_operational(inner.as_ref(), &ids[1]) & DrawerFeatureFlags::REPRESENTED_BY_VAGUE, 0);

    let all: Vec<&str> = ids.iter().map(String::as_str).collect();
    stage_peer_mark(inner.as_ref(), &racing, &ids[3]);
    store.fold_in_transactionally(&vague("v2"), &v1.id, &all, "alice", NOW + 20).unwrap();
    assert_mark_survives(inner.as_ref(), &racing, &ids[3], "fold_in_transactionally");
    assert_ne!(stored_operational(inner.as_ref(), &ids[3]) & DrawerFeatureFlags::REPRESENTED_BY_VAGUE, 0);
}
