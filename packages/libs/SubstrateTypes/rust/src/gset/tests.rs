// codechi:test zit
// Over 300 lines: gset's whole test module, kept in one file so test IDs stay gset::tests::<name>.

use super::*;

fn make_entry(id_byte: u8, physical_time: i64, node_id: i32,
              row_id: RowId) -> AuditEntry {
    AuditEntry {
        id: [id_byte; 32],
        hlc: HLC::new(physical_time, 0, node_id),
        verb: AuditVerb::Capture,
        row_id,
        field_path: "test.field".to_string(),
        before_value: None,
        after_value: Some(AuditValue::Integer(42)),
        origin_row_id: None,
    }
}

/// Twin of `auditEntryDecodesExplicitNullOptionals` in GSetAuditLogTests.swift.
#[cfg(feature = "serde-support")]
#[test]
fn audit_entry_decodes_explicit_null_optionals() {
    let mut wire = serde_json::to_value(make_entry(1, 1000, 1, RowId(1))).unwrap();
    for key in ["beforeValue", "afterValue", "originRowID"] {
        wire[key] = serde_json::Value::Null;
    }
    let decoded: AuditEntry = serde_json::from_value(wire.clone()).unwrap();
    assert_eq!(decoded.before_value, None);
    assert_eq!(decoded.after_value, None);
    assert_eq!(decoded.origin_row_id, None);
    let log: GSetAuditLog = serde_json::from_value(serde_json::json!({"entries": [wire]})).unwrap();
    assert_eq!(log.len(), 1);
}

/// Twin of `auditVerbWireStrings` in AuditVerbTests.swift.
#[cfg(feature = "serde-support")]
#[test]
fn audit_verb_wire_strings() {
    for (verb, text) in [
        (AuditVerb::Capture, "capture"), (AuditVerb::Mutate, "mutate"),
        (AuditVerb::Retract, "retract"), (AuditVerb::Sync, "sync"),
        (AuditVerb::Pair, "pair"), (AuditVerb::Unpair, "unpair"),
        (AuditVerb::Derive, "derive"), (AuditVerb::Decay, "decay"),
        (AuditVerb::Promote, "promote"), (AuditVerb::Migrate, "migrate"),
        (AuditVerb::DreamCompact, "dreamCompact"),
    ] {
        assert_eq!(serde_json::to_value(verb).unwrap(), serde_json::json!(text));
        assert_eq!(serde_json::from_value::<AuditVerb>(serde_json::json!(text)).unwrap(), verb);
    }
    for text in ["DreamCompact", "dream_compact"] {
        assert!(serde_json::from_value::<AuditVerb>(serde_json::json!(text)).is_err());
    }
}

/// Twin of `emptyLogWireShape` in GSetAuditLogTests.swift.
#[cfg(feature = "serde-support")]
#[test]
fn empty_log_wire_shape() {
    let wire = serde_json::to_string(&GSetAuditLog::new()).unwrap();
    assert_eq!(wire, r#"{"entries":[]}"#);
    assert_eq!(serde_json::from_str::<GSetAuditLog>(&wire).unwrap().len(), 0);
}

/// Twin of `auditEntryOptionalFieldsWireShape` in AuditEntryTests.swift.
#[cfg(feature = "serde-support")]
#[test]
fn audit_entry_optional_fields_wire_shape() {
    use std::collections::BTreeSet;

    let entry = AuditEntry {
        id: [0x01; 32],
        hlc: HLC::new(1000, 2, 3),
        verb: AuditVerb::Capture,
        row_id: RowId(0x00112233_4455_6677_8899_aabbccddeeff),
        field_path: "adjective.state".to_string(),
        before_value: None,
        after_value: None,
        origin_row_id: None,
    };
    let populated = AuditEntry {
        before_value: Some(AuditValue::Bitmap(42)),
        after_value: Some(AuditValue::Integer(-1)),
        origin_row_id: Some(RowId(0xffeeddcc_bbaa_9988_7766_554433221100)),
        ..entry.clone()
    };
    let wire = serde_json::to_value(&populated).unwrap();
    let object = wire.as_object().unwrap();
    assert_eq!(
        object.keys().map(String::as_str).collect::<BTreeSet<_>>(),
        ["id", "hlc", "verb", "rowID", "fieldPath", "beforeValue", "afterValue", "originRowID"]
            .into_iter().collect(),
    );
    assert_eq!(object.get("beforeValue"), Some(&serde_json::json!({"bitmap": 42})));
    assert_eq!(object.get("afterValue"), Some(&serde_json::json!({"integer": -1})));
    assert_eq!(object.get("originRowID"), Some(&serde_json::json!("FFEEDDCC-BBAA-9988-7766-554433221100")));
    assert_eq!(object.get("rowID"), Some(&serde_json::json!("00112233-4455-6677-8899-AABBCCDDEEFF")));

    let wire = serde_json::to_value(&entry).unwrap();
    let object = wire.as_object().unwrap();
    assert_eq!(
        object.keys().map(String::as_str).collect::<BTreeSet<_>>(),
        ["id", "hlc", "verb", "rowID", "fieldPath"].into_iter().collect(),
    );
    assert!(object.get("beforeValue").is_none());
    assert!(object.get("afterValue").is_none());
    assert!(object.get("originRowID").is_none());
}

#[cfg(feature = "serde-support")]
#[test]
fn serde_rejects_noncanonical_uuids() {
    let canonical = "00112233-4455-6677-8899-AABBCCDDEEFF";
    let entry = make_entry(1, 1000, 1, RowId(1));
    for field in ["rowID", "originRowID"] {
        for text in [canonical.to_string(), canonical.to_lowercase()] {
            let mut wire = serde_json::to_value(&entry).unwrap();
            wire[field] = serde_json::json!(text);
            let json = serde_json::to_string(&wire).unwrap();
            let decoded: AuditEntry = serde_json::from_str(&json).unwrap();
            let expected = RowId(0x00112233445566778899aabbccddeeff);
            assert_eq!(if field == "rowID" { Some(decoded.row_id) } else { decoded.origin_row_id }, Some(expected));
        }
        for text in [
            "00112233-4455-6677-8899-AABBCCDDEEFFg",
            "00112233445566778899AABBCCDDEEFF",
            "0011223-34455-6677-8899-AABBCCDDEEFF",
            "+0112233-4455-6677-8899-AABBCCDDEEFF",
            "00112233-4455-6677-8899-AABBCCDDEEFF0",
            "g0112233-4455-6677-8899-AABBCCDDEEFF",
            "00112233-4455-6677-8899-AABBCCDDEEé",
        ] {
            let mut wire = serde_json::to_value(&entry).unwrap();
            wire[field] = serde_json::json!(text);
            let json = serde_json::to_string(&wire).unwrap();
            assert!(serde_json::from_str::<AuditEntry>(&json).is_err(), "{field}: {text}");
            let log_json = serde_json::json!({"entries": [wire]}).to_string();
            assert!(serde_json::from_str::<GSetAuditLog>(&log_json).is_err(), "{field}: {text}");
        }
    }
}

/// Pins SPEC § 5.10's exactly-36-bytes rule: a NUL suffix adds bytes, so the string is rejected, not cut at the NUL.
#[cfg(feature = "serde-support")]
#[test]
fn serde_rejects_nul_suffixed_uuids() {
    let canonical = "00112233-4455-6677-8899-AABBCCDDEEFF";
    let entry = make_entry(1, 1000, 1, RowId(1));
    for field in ["rowID", "originRowID"] {
        // Positive control: the canonical string alone decodes for this field,
        // so the rejections below are about the suffix.
        let mut wire = serde_json::to_value(&entry).unwrap();
        wire[field] = serde_json::json!(canonical);
        let json = serde_json::to_string(&wire).unwrap();
        let decoded: AuditEntry = serde_json::from_str(&json).unwrap();
        let expected = RowId(0x00112233445566778899aabbccddeeff);
        assert_eq!(if field == "rowID" { Some(decoded.row_id) } else { decoded.origin_row_id }, Some(expected));

        for text in [
            "00112233-4455-6677-8899-AABBCCDDEEFF\u{0}",
            "00112233-4455-6677-8899-AABBCCDDEEFF\u{0}junk",
        ] {
            let mut wire = serde_json::to_value(&entry).unwrap();
            wire[field] = serde_json::json!(text);
            let json = serde_json::to_string(&wire).unwrap();
            assert!(serde_json::from_str::<AuditEntry>(&json).is_err(), "{field}: {text:?}");
            let log_json = serde_json::json!({"entries": [wire]}).to_string();
            assert!(serde_json::from_str::<GSetAuditLog>(&log_json).is_err(), "{field}: {text:?}");
        }
    }
}

/// Twin of `serdeRejectsWrongLengthIds` in GSetAuditLogTests.swift.
/// SPEC § 5.3: the entry id is a 32-byte content hash, so an id of any other
/// length must fail to decode, both as a bare AuditEntry and inside a GSetAuditLog.
#[cfg(feature = "serde-support")]
#[test]
fn serde_rejects_wrong_length_ids() {
    let entry = make_entry(1, 1000, 1, RowId(1));
    // Positive controls: the 32-element id decodes at both levels, so the
    // rejections below are about the length alone.
    let json = serde_json::to_string(&entry).unwrap();
    let decoded: AuditEntry = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded.id, [1; 32]);
    let control_log_json = serde_json::json!({"entries": [serde_json::to_value(&entry).unwrap()]}).to_string();
    let control_log: GSetAuditLog = serde_json::from_str(&control_log_json).unwrap();
    assert_eq!(control_log.len(), 1);

    for count in [31, 33] {
        let mut wire = serde_json::to_value(&entry).unwrap();
        wire["id"] = serde_json::Value::Array(vec![serde_json::json!(1); count]);
        let json = serde_json::to_string(&wire).unwrap();
        assert!(serde_json::from_str::<AuditEntry>(&json).is_err(), "id length {count}");
        let log_json = serde_json::json!({"entries": [wire]}).to_string();
        assert!(serde_json::from_str::<GSetAuditLog>(&log_json).is_err(), "id length {count}");
    }
}

#[test]
fn add_rejects_id_collision() {
    let original = make_entry(1, 1000, 1, RowId(1));
    let collision = make_entry(1, 2000, 1, RowId(1));
    let mut log = GSetAuditLog::from_entries(vec![original]);
    let before = log.ordered_entries();
    assert_eq!(log.add(collision), Err(GSetError::IdCollision { id: [1; 32] }));
    assert_eq!(log.ordered_entries(), before);
}

#[test]
fn merge_rejects_id_collision_atomically() {
    let incoming = GSetAuditLog::from_entries(vec![
        make_entry(1, 2000, 1, RowId(1)),
        make_entry(2, 2000, 1, RowId(1)),
    ]);
    // Put the collision last in this store's iteration order, so a
    // check-and-insert loop would expose its partial mutation.
    let collision = incoming.entries.values().last().unwrap();
    let original = make_entry(collision.id[0], 1000, 1, RowId(1));
    let mut log = GSetAuditLog::from_entries(vec![original]);
    let before = log.ordered_entries();
    assert_eq!(log.merge(&incoming), Err(GSetError::IdCollision { id: collision.id }));
    assert_eq!(log.ordered_entries(), before);
}

#[cfg(feature = "serde-support")]
#[test]
fn decoding_rejects_id_collision() {
    let original = make_entry(1, 1000, 1, RowId(1));
    let collision = make_entry(1, 2000, 1, RowId(1));
    let json = serde_json::json!({"entries": [original.clone(), collision]}).to_string();
    assert!(serde_json::from_str::<GSetAuditLog>(&json).is_err());
    let json = serde_json::json!({"entries": [original.clone(), original.clone()]}).to_string();
    let log: GSetAuditLog = serde_json::from_str(&json).unwrap();
    assert_eq!(log.ordered_entries(), vec![original]);
}

#[test]
fn equal_hlc_entries_use_id_tie_break() {
    // The pair pins ids 02 then 01; the small permutation also rules out
    // accidental agreement with the store's unspecified iteration order.
    for count in [2, 16] {
        let expected: Vec<_> = (1..=count).map(|id| make_entry(id, 2000, 1, RowId(1))).collect();
        let log = GSetAuditLog::from_entries(expected.iter().rev().cloned().collect());
        assert_eq!(log.ordered_entries(), expected);
        assert_eq!(log.entries_for_row(RowId(1)), expected);
        assert_eq!(log.entries_since(&HLC::new(1000, 0, 1)), expected);
    }
}

#[test]
fn constructor_keeps_last_colliding_entry() {
    let first = make_entry(1, 1000, 1, RowId(1));
    let last = make_entry(1, 2000, 1, RowId(1));
    let log = GSetAuditLog::from_entries(vec![first, last.clone()]);
    assert_eq!(log.ordered_entries(), vec![last]);
}

#[cfg(feature = "serde-support")]
#[test]
fn audit_value_rejects_invalid_tag_objects() {
    for json in [r#"{"bitmap":1,"integer":2}"#, r#"{"bitmap":1,"foo":2}"#, r#"{"bitmap":null}"#, "{}"] {
        assert!(serde_json::from_str::<AuditValue>(json).is_err(), "{json}");
    }
}

/// Twin of `auditValueWireShape` in AuditValueTests.swift.
#[cfg(feature = "serde-support")]
#[test]
fn audit_value_wire_shape() {
    for (value, json) in [
        (AuditValue::Bitmap(42), r#"{"bitmap":42}"#),
        (AuditValue::String("hello".to_string()), r#"{"string":"hello"}"#),
        (
            AuditValue::Fingerprint(Fingerprint256::new(1, 2, 3, 4)),
            r#"{"fingerprint":{"block0":1,"block1":2,"block2":3,"block3":4}}"#,
        ),
        (AuditValue::Integer(-1), r#"{"integer":-1}"#),
    ] {
        assert_eq!(serde_json::to_string(&value).unwrap(), json);
    }
    assert_eq!(
        serde_json::from_str::<AuditValue>(r#"{"integer":-1}"#).unwrap(),
        AuditValue::Integer(-1),
    );
}

/// Twin of `auditValueAcceptsSingleKnownTag` in AuditValueTests.swift.
#[cfg(feature = "serde-support")]
#[test]
fn audit_value_accepts_single_known_tag() {
    for json in [
        r#"{"bitmap":1}"#,
        r#"{"string":"hello"}"#,
        r#"{"integer":-1}"#,
        r#"{"fingerprint":{"block0":1,"block1":2,"block2":3,"block3":4}}"#,
    ] {
        let decoded: AuditValue = serde_json::from_str(json).unwrap();
        assert_eq!(serde_json::to_value(decoded).unwrap(), serde_json::from_str::<serde_json::Value>(json).unwrap());
    }
}

#[test]
fn add_is_idempotent() {
    let mut log = GSetAuditLog::new();
    let e = make_entry(0xAA, 1000, 1, RowId(1));
    log.add(e.clone()).unwrap();
    log.add(e.clone()).unwrap();
    assert_eq!(log.len(), 1);
}

#[test]
fn merge_is_commutative() {
    let e1 = make_entry(0x01, 1000, 1, RowId(1));
    let e2 = make_entry(0x02, 2000, 2, RowId(1));

    let a = GSetAuditLog::from_entries(vec![e1.clone()]);
    let b = GSetAuditLog::from_entries(vec![e2.clone()]);

    let mut a_then_b = a.clone();
    a_then_b.merge(&b).unwrap();

    let mut b_then_a = b.clone();
    b_then_a.merge(&a).unwrap();

    assert_eq!(a_then_b.len(), b_then_a.len());
    assert_eq!(a_then_b.ordered_entries(), b_then_a.ordered_entries());
}

#[test]
fn merge_is_idempotent() {
    let e = make_entry(0x05, 1000, 1, RowId(1));
    let mut log = GSetAuditLog::from_entries(vec![e]);
    let copy = log.clone();
    log.merge(&copy).unwrap();
    assert_eq!(log.len(), 1);
}

#[test]
fn ordered_entries_are_hlc_sorted() {
    let e1 = make_entry(0x01, 3000, 1, RowId(1));
    let e2 = make_entry(0x02, 1000, 1, RowId(1));
    let e3 = make_entry(0x03, 2000, 1, RowId(1));
    let log = GSetAuditLog::from_entries(vec![e1, e2, e3]);
    let ordered = log.ordered_entries();
    assert_eq!(ordered[0].hlc.physical_time, 1000);
    assert_eq!(ordered[1].hlc.physical_time, 2000);
    assert_eq!(ordered[2].hlc.physical_time, 3000);
}

#[test]
fn entries_since_excludes_cutoff() {
    let e1 = make_entry(0x01, 1000, 1, RowId(1));
    let e2 = make_entry(0x02, 2000, 1, RowId(1));
    let e3 = make_entry(0x03, 3000, 1, RowId(1));
    let log = GSetAuditLog::from_entries(vec![e1, e2, e3]);
    let cutoff = HLC::new(2000, 0, 1);
    let since = log.entries_since(&cutoff);
    assert_eq!(since.len(), 1);
    assert_eq!(since[0].hlc.physical_time, 3000);
}

// Pins the wire order: the serialized `entries` array is sorted by id
// byte-lex, whatever order the entries were inserted in.
#[cfg(feature = "serde-support")]
#[test]
fn serialized_entries_are_sorted_by_id() {
    let e_high = make_entry(0x03, 1000, 1, RowId(1));
    let e_low = make_entry(0x01, 2000, 1, RowId(1));
    let e_mid = make_entry(0x02, 3000, 1, RowId(1));
    let log = GSetAuditLog::from_entries(vec![e_high, e_low, e_mid]);
    let wire = serde_json::to_value(&log).unwrap();
    let entries: Vec<AuditEntry> = wire["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| serde_json::from_value(v.clone()).unwrap())
        .collect();
    let ids: Vec<[u8; 32]> = entries.iter().map(|e| e.id).collect();
    assert_eq!(ids, vec![[0x01; 32], [0x02; 32], [0x03; 32]]);
}
