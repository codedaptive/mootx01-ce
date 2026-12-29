use super::*;
use crate::drawer::Drawer;
use crate::drawer_store::DrawerStore;
use crate::drawer_store_inmemory::InMemoryDrawerStore;
use crate::adjectives::State;
use persistence_kit::inmemory::InMemoryStorage;
use substrate_types::RowVerb;
use uuid::Uuid;

pub(super) const NOW: i64 = 1_700_000_000;
pub(super) const ID: &str = "c3c3c3c3-c3c3-4c3c-8c3c-c3c3c3c3c3c3";

/// The ways a drawer reaches this device "ever accepted".
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Mark { AuditAndBit, AuditOnly, BitOnly }

pub(super) struct Fixture { pub(super) raw: Arc<dyn Storage>, pub(super) store: InMemoryDrawerStore, pub(super) seam: InboundSyncStorage }

pub(super) fn key() -> StoragePredicate { StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(ID.into())) }

fn set_operational(raw: &dyn Storage, value: i64) {
    raw.row_store().update("drawers", BTreeMap::from([("operationalBitmap".to_string(), TypedValue::Bitmap(value))]),
        &key()).unwrap();
}

pub(super) fn fixture(mark: Option<Mark>) -> Fixture {
    let raw: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store = InMemoryDrawerStore::with_dyn_storage(raw.clone(), NOW, None).unwrap();
    let mut drawer = Drawer::new(ID, "a note the owner accepted", &Uuid::new_v4().to_string(), "test", NOW, "test-v1");
    drawer.udc_code = "001".to_string();
    drawer.adjective_bitmap = 3 << 18;
    store.add_drawer(&drawer, NOW).unwrap();
    match mark {
        Some(Mark::AuditAndBit | Mark::AuditOnly) => {
            store.mutate_state(ID, State::Accepted, RowVerb::Promote, "test", None, NOW + 100).unwrap();
            store.mutate_state(ID, State::Contested, RowVerb::Contest, "test", None, NOW + 200).unwrap();
            if mark == Some(Mark::AuditOnly) { set_operational(raw.as_ref(), 0); }
        }
        Some(Mark::BitOnly) => set_operational(raw.as_ref(), DrawerFeatureFlags::EVER_ACCEPTED),
        None => {}
    }
    Fixture { seam: InboundSyncStorage::new(raw.clone(), Arc::new(|| NOW)), raw, store }
}

/// The row a peer that expunged the drawer sends: the stored row, less its
/// generated columns, with its state tombstoned (and bit 26 set, as
/// `expunge_gated` writes) and its content zeroed.
pub(super) fn expunged_row(f: &Fixture) -> BTreeMap<String, TypedValue> {
    let row = f.raw.row_store().query("drawers", Some(&key()), &[], Some(1), None).unwrap().remove(0);
    let mut values: BTreeMap<String, TypedValue> =
        row.values.into_iter().filter(|(k, _)| !k.starts_with("g_")).collect();
    let adjective = bits(values.get("adjectiveBitmap")).unwrap_or(0);
    values.insert("adjectiveBitmap".into(),
        TypedValue::Bitmap((adjective & !63) | RowState::Tombstoned as i64 | (1 << 26)));
    values.insert("content".into(), TypedValue::Text(String::new()));
    values
}

pub(super) fn assert_refused<T: std::fmt::Debug>(label: &str, result: StorageResult<T>) {
    match result {
        Err(StorageError::ConstraintViolation { detail }) => assert_eq!(detail, EVER_ACCEPTED_ERASE_REFUSAL, "{label}"),
        other => panic!("{label}: expected the S-3 refusal, got {other:?}"),
    }
}

pub(super) fn assert_intact(f: &Fixture, label: &str) {
    let after = f.store.get_drawer(ID).unwrap().unwrap_or_else(|| panic!("{label}: the drawer survives"));
    assert_eq!(after.content, "a note the owner accepted", "{label}");
    assert!(after.tombstoned_at.is_none() && after.adjective_bitmap & 63 != RowState::Tombstoned as i64, "{label}");
}
