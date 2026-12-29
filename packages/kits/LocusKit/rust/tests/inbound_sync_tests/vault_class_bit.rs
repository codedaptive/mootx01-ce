// codechi:test rit
//! The vault-class bit 30: carried from a peer, never cleared by one, and set by the vault-import rule.

use std::collections::BTreeMap;
use std::sync::Arc;

use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_operational::DrawerFeatureFlags as Flags;
use locus_kit::inbound_sync::InboundSyncStorage;
use persistence_kit::*;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use uuid::Uuid;

use crate::scratch::ScratchDir;

use super::support::{Minimal, minimal, row, stored};

/// The vault-class bit 30 is carried, not device-local: a peer's set bit
/// arrives, and a held bit is never cleared by a peer row that lacks it (on the
/// same content, changed content, or a changed kind).
#[test]
fn the_vault_class_bit_is_carried_and_a_peer_never_clears_a_held_mark() {
    let m = minimal();
    m.seam.row_store().upsert_sync("drawers", row(Some("note"), Some(TypedValue::Bitmap(Flags::IS_VAULT_CLASS | Flags::HAS_LINKS))), &["id".into()]).unwrap();
    assert_eq!(stored(&m, "drawers"), Some(Flags::IS_VAULT_CLASS | Flags::HAS_LINKS), "a peer's mark arrives with the row");
    for (content, bits) in [("note", Flags::HAS_LINKS), ("edited by an older peer", 0), ("edited", 2 << 6)] {
        m.seam.row_store().upsert_sync("drawers", row(Some(content), Some(TypedValue::Bitmap(bits))), &["id".into()]).unwrap();
        assert_eq!(stored(&m, "drawers").map(|b| b & Flags::IS_VAULT_CLASS), Some(Flags::IS_VAULT_CLASS), "{content}: the held mark stays");
    }
    let m = minimal();
    m.seam.row_store().upsert_sync("drawers", row(Some("plain"), Some(TypedValue::Bitmap(Flags::HAS_LINKS))), &["id".into()]).unwrap();
    assert_eq!(stored(&m, "drawers").map(|b| b & Flags::IS_VAULT_CLASS), Some(0), "an unmarked row stays unmarked");
}

/// The vault-import rule at the seam (LOCUSKIT_SPEC § operationalBitmap bit 30,
/// The vault-import rule): an inbound drawer that
/// matches it (channel ImportedFile, actor not the JSON or palace importer) and
/// lacks bit 30 is stored with bit 30, with a sent bitmap or with the stored
/// one when none is sent; the actor falls back to the stored row's.
#[test]
fn a_drawer_matching_the_vault_import_rule_arrives_marked() {
    let scratch = ScratchDir::new("inbound-rule");
    let path = scratch.file("locus_inbound_rule.sqlite");
    let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 });
    let base: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).expect("create"));
    base.open(&SchemaDeclaration::new("InboundRuleTest", 1, vec![TableDeclaration::new("drawers",
        vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("content"), ColumnDeclaration::text("addedBy").nullable(),
             ColumnDeclaration::bitmap("operationalBitmap")],
        vec!["id".to_string()])])).expect("schema");
    let m = Minimal { seam: InboundSyncStorage::new(base.clone(), crate::support::fixed_clock::fixed_clock()), base, _scratch: scratch };
    let imported = CaptureChannel::ImportedFile.raw_value();
    let vault = Flags::IS_VAULT_CLASS;
    let send = |id: &str, actor: Option<&str>, bits: Option<i64>| {
        let mut values = BTreeMap::from([("id".to_string(), TypedValue::Text(id.into())),
                                         ("content".to_string(), TypedValue::Text("a note".into()))]);
        if let Some(actor) = actor { values.insert("addedBy".into(), TypedValue::Text(actor.into())); }
        if let Some(bits) = bits { values.insert("operationalBitmap".into(), TypedValue::Bitmap(bits)); }
        m.seam.row_store().upsert_sync("drawers", values, &["id".into()]).unwrap();
    };
    let bits_of = |id: &str| -> i64 {
        let rows = m.base.row_store().query("drawers",
            Some(&StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(id.into()))), &[], None, None).unwrap();
        match rows[0].get("operationalBitmap") { Some(TypedValue::Bitmap(b)) | Some(TypedValue::Int(b)) => *b, other => panic!("{other:?}") }
    };
    // A new row from an older peer: marked, every other bit kept.
    send("vault", Some("vault-author"), Some(imported | Flags::HAS_LINKS));
    assert_eq!(bits_of("vault"), imported | Flags::HAS_LINKS | vault);
    // The JSON and palace importers' rows, and a typed row, stay unmarked.
    for actor in locus_kit::vault_import_rule::OTHER_IMPORTERS {
        send(actor, Some(actor), Some(imported));
        assert_eq!(bits_of(actor), imported, "{actor}");
    }
    send("typed", Some("vault-author"), Some(CaptureChannel::Typed.raw_value()));
    assert_eq!(bits_of("typed") & vault, 0);
    // A held unmarked row the rule matches gains bit 30 on an upsert that sends
    // no bitmap and no actor (the stored actor is read).
    m.base.row_store().insert("drawers", BTreeMap::from([("id".to_string(), TypedValue::Text("held".into())),
        ("content".to_string(), TypedValue::Text("a note".into())), ("addedBy".to_string(), TypedValue::Text("vault-author".into())),
        ("operationalBitmap".to_string(), TypedValue::Bitmap(imported))])).unwrap();
    send("held", None, None);
    assert_eq!(bits_of("held"), imported | vault, "the stored bitmap gains the mark");
    // A held JSON-import row: a sent bitmap with no actor reads the stored actor.
    send("json-held", Some(locus_kit::vault_import_rule::JSON_IMPORTER_ACTOR), Some(imported));
    send("json-held", None, Some(imported | Flags::HAS_LINKS));
    assert_eq!(bits_of("json-held"), imported | Flags::HAS_LINKS, "the stored JSON actor keeps it unmarked");
    // A stored unmarked row the rule matches stays in it whatever a peer sends:
    // (a) the actor relabelled to an importer, (b) the channel moved to typed
    // with no actor. Both arrive with bit 30.
    for (id, actor, bits) in [("relabelled", Some(locus_kit::vault_import_rule::JSON_IMPORTER_ACTOR), imported),
                              ("rechannelled", None, CaptureChannel::Typed.raw_value())] {
        m.base.row_store().insert("drawers", BTreeMap::from([("id".to_string(), TypedValue::Text(id.into())),
            ("content".to_string(), TypedValue::Text("a note".into())), ("addedBy".to_string(), TypedValue::Text("vault-author".into())),
            ("operationalBitmap".to_string(), TypedValue::Bitmap(imported))])).unwrap();
        send(id, actor, Some(bits));
        assert_ne!(bits_of(id) & vault, 0, "{id}: a write never moves a row out of the rule");
    }
}
