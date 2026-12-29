// codechi:test rit
//! The ever-accepted bit: carried from a peer, and marked by an accepted state.

use std::collections::BTreeMap;
use std::sync::Arc;

use locus_kit::drawer_operational::DrawerFeatureFlags as Flags;
use locus_kit::inbound_sync::InboundSyncStorage;
use persistence_kit::*;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use uuid::Uuid;

use crate::scratch::ScratchDir;

use super::support::{Minimal, row, stored};

/// The ever-accepted bit 31 is carried, not device-local (LOCUSKIT_SPEC
/// § operationalBitmap bit 31): a
/// peer never clears a held mark, and a drawer whose incoming or stored state
/// is accepted is stored with it, so a peer that predates the bit still marks
/// the row here.
#[test]
fn the_ever_accepted_bit_is_carried_and_an_accepted_state_marks_it() {
    use substrate_types::RowState;
    let ever = Flags::EVER_ACCEPTED;
    let links = Flags::HAS_LINKS;
    let accepted = RowState::Accepted as i64;
    let contested = RowState::Contested as i64;
    let seam = || {
        let scratch = ScratchDir::new("inbound-ever");
        let path = scratch.file("locus_inbound_ever.sqlite");
        let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 });
        let base: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).expect("create"));
        // A sent adjectiveBitmap runs the arrival re-grade, which reads the
        // drawer's facts, so the schema carries an (empty) kg_facts table.
        base.open(&SchemaDeclaration::new("InboundEverAcceptedTest", 1, vec![
            TableDeclaration::new("drawers",
                vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("content"),
                     ColumnDeclaration::bitmap("adjectiveBitmap"), ColumnDeclaration::bitmap("operationalBitmap")],
                vec!["id".to_string()]),
            TableDeclaration::new("kg_facts",
                vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("sourceDrawerID"),
                     ColumnDeclaration::bitmap("adjectiveBitmap"), ColumnDeclaration::bitmap("operationalBitmap")],
                vec!["id".to_string()]),
        ])).expect("schema");
        Minimal { seam: InboundSyncStorage::new(base.clone(), crate::support::fixed_clock::fixed_clock()), base, _scratch: scratch }
    };
    let send = |m: &Minimal, content: &str, state: i64, bits: Option<i64>| {
        let mut values = row(Some(content), bits.map(TypedValue::Bitmap));
        values.insert("adjectiveBitmap".into(), TypedValue::Bitmap(state));
        m.seam.row_store().upsert_sync("drawers", values, &["id".into()]).unwrap();
    };
    // A peer's mark arrives; later rows without it never clear it.
    let m = seam();
    send(&m, "note", contested, Some(ever | links));
    assert_eq!(stored(&m, "drawers"), Some(ever | links));
    for (content, bits) in [("note", links), ("edited by an older peer", 0), ("edited", 2 << 6)] {
        send(&m, content, contested, Some(bits));
        assert_eq!(stored(&m, "drawers").map(|b| b & ever), Some(ever), "{content}: the held mark stays");
    }
    // An older peer sends an accepted row without the bit: it arrives marked.
    let m = seam();
    send(&m, "note", accepted, Some(links));
    assert_eq!(stored(&m, "drawers"), Some(ever | links));
    // A stored accepted row that an older peer moves out of accepted keeps the mark it gains.
    let m = seam();
    m.base.row_store().insert("drawers", BTreeMap::from([
        ("id".to_string(), TypedValue::Text("d1".into())), ("content".to_string(), TypedValue::Text("note".into())),
        ("adjectiveBitmap".to_string(), TypedValue::Bitmap(accepted)), ("operationalBitmap".to_string(), TypedValue::Bitmap(0)),
    ])).unwrap();
    send(&m, "note", contested, Some(0));
    assert_eq!(stored(&m, "drawers"), Some(ever));
    // A row that was never accepted stays unmarked.
    let m = seam();
    send(&m, "plain", contested, Some(links));
    assert_eq!(stored(&m, "drawers"), Some(links));
}
