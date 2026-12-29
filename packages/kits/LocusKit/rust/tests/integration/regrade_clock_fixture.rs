use std::collections::BTreeMap;
use std::sync::Arc;

use locus_kit::adjectives::{AdjectiveSensitivity, Trust};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::fact_source_regrade::backfill_accepted;
use locus_kit::frames::{CaptureFrame, MutationKind};
use locus_kit::inbound_sync::InboundSyncStorage;
use locus_kit::kg_fact::KGFact;
use persistence_kit::*;
use substrate_types::RowState;
use uuid::Uuid;

use crate::scratch::ScratchDir;

pub const NOW: i64 = 1_790_000_000_000;

pub struct Fixture {
    pub scratch: ScratchDir,
    pub store: Arc<SqliteDrawerStore>,
    pub storage: Arc<dyn Storage>,
    pub source_id: String,
    pub fact_id: String,
    pub arrival_id: String,
    raised: i64,
}

impl Fixture {
    pub fn new(case: &str) -> Self {
        let scratch = ScratchDir::new("seam-backfill-clock");
        let store = Arc::new(SqliteDrawerStore::from_path(&scratch.file("estate.sqlite"), NOW, None, 5.0).unwrap());
        let estate = Estate::create(store.clone() as Arc<dyn DrawerStore>, OwnerCredentials::new("test-owner"), None).unwrap();
        let source = estate.capture(CaptureFrame::new("source", CaptureChannel::Typed, "test",
            LatticeAnchor::udc("004"), "test-agent", "test-v1"), NOW).unwrap();
        estate.mutate_at(&source.id, MutationKind::CorrectTrust(Trust::Canonical), None, NOW).unwrap();
        let storage = store.storage().unwrap();
        let held = read_row(storage.as_ref(), "drawers", &source.id);
        let held_bits = bits(&held);
        assert_eq!((held_bits >> 18) & 63, Trust::Canonical.raw_value(), "{case}: canonical source");
        assert_eq!((held_bits >> 6) & 63, AdjectiveSensitivity::Normal.raw_value(), "{case}: normal source");
        let fact_id = Uuid::new_v4().to_string();
        let mut fact = KGFact::new(fact_id.clone(), "s".into(), "p".into(), "o".into(), source.id.clone(), NOW);
        fact.adjective_bitmap = (held_bits & !63) | RowState::Accepted as i64;
        estate.add_kg_fact(&fact).unwrap();
        let raised = (held_bits & !(63 << 6)) | (AdjectiveSensitivity::Elevated.raw_value() << 6);
        if case == "accepted_backfill" || case == "arrival" {
            storage.row_store().update("drawers", BTreeMap::from([("adjectiveBitmap".into(), TypedValue::Bitmap(raised))]),
                &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(source.id.clone()))).unwrap();
        }
        let before_drawer = read_row(storage.as_ref(), "drawers", &source.id);
        let before_fact = read_row(storage.as_ref(), "kg_facts", &fact_id);
        assert_eq!(bits(&before_fact) & 63, RowState::Accepted as i64, "{case}: accepted fact");
        assert_eq!(before_fact.get("sourceDrawerID"), Some(&TypedValue::Text(source.id.clone())), "{case}: fact source");
        assert_eq!((bits(&before_fact) >> 6) & 63, AdjectiveSensitivity::Normal.raw_value(), "{case}: fact filed laxer");
        assert_eq!(bits(&before_drawer), if case == "accepted_backfill" || case == "arrival" { raised } else { held_bits }, "{case}: source held");
        Self { scratch, store, storage, source_id: source.id, fact_id, arrival_id: Uuid::new_v4().to_string(), raised }
    }

    pub fn regrade_row(&self) -> BTreeMap<String, TypedValue> {
        let mut row = self.row("drawers", &self.source_id);
        row.retain(|key, _| !key.starts_with("g_"));
        row.insert("adjectiveBitmap".into(), TypedValue::Bitmap(self.raised));
        row
    }

    pub fn row(&self, table: &str, id: &str) -> BTreeMap<String, TypedValue> {
        read_row(self.storage.as_ref(), table, id)
    }

    pub fn rows(&self, table: &str) -> Vec<BTreeMap<String, TypedValue>> {
        self.storage.row_store().query(table, None, &[], None, None).unwrap()
            .into_iter().map(|row| row.values).collect()
    }

    pub fn run(&self, case: &str) -> Result<(), locus_kit::error::LocusKitError> {
        if case == "accepted_backfill" {
            return backfill_accepted(self.storage.as_ref(), NOW).map(|_| ());
        }
        let table = if case == "arrival" { "kg_facts" } else { "drawers" };
        let id = if case == "arrival" { &self.fact_id } else { &self.source_id };
        let mut sent = self.row(table, id);
        sent.retain(|key, _| !key.starts_with("g_"));
        match case {
            "seam" => { sent.insert("adjectiveBitmap".into(), TypedValue::Bitmap(self.raised)); }
            "erase" => { sent.insert("tombstonedAt".into(), TypedValue::Timestamp(NOW)); }
            "arrival" => { sent.insert("id".into(), TypedValue::Text(self.arrival_id.clone())); }
            _ => panic!("unknown case {case}"),
        }
        InboundSyncStorage::new(self.storage.clone(), Arc::new(|| NOW)).row_store()
            .upsert_sync(table, sent, &["id".into()]).map(|_| ())
            .map_err(locus_kit::error::LocusKitError::Storage)
    }
}

fn read_row(storage: &dyn Storage, table: &str, id: &str) -> BTreeMap<String, TypedValue> {
    let rows = storage.row_store().query(table,
        Some(&StoragePredicate::Eq(Column::new(table, "id"), TypedValue::Text(id.into()))),
        &[], None, None).unwrap();
    assert_eq!(rows.len(), 1, "held {table} row");
    rows[0].values.clone()
}

fn bits(values: &BTreeMap<String, TypedValue>) -> i64 {
    match values.get("adjectiveBitmap") {
        Some(TypedValue::Bitmap(value)) | Some(TypedValue::Int(value)) => *value,
        other => panic!("unreadable adjective bitmap {other:?}"),
    }
}
