use super::*;

/// The held rows an inbound drawer row would erase: the predicate on its `id`,
/// in every spelling ([`crate::id_binding::text_id_spellings`], so a peer cannot
/// reach a held drawer through another letter case), when the row is a drawer
/// that carries either erase marker: a sent state (`adjectiveBitmap` bits 0-5) of
/// tombstoned, which only an expunge writes, or a non-null `tombstonedAt`, under
/// any letter case of the key (SQLite column names are case-insensitive). Every
/// reader that hides a gone drawer reads `tombstonedAt`, so it is an erase marker
/// on its own. `None` for any other row.
pub(super) fn expunged_drawer(t: &str, v: &BTreeMap<String, TypedValue>) -> Option<StoragePredicate> {
    let spellings = drawer_id_spellings(t, v)?;
    let tombstoned_state = adjective(v).is_some_and(|bits| bits & 0x3F == RowState::Tombstoned as i64);
    let stamps_tombstone = v.iter().any(|(key, value)|
        key.eq_ignore_ascii_case("tombstonedAt") && !matches!(value, TypedValue::Null));
    if !tombstoned_state && !stamps_tombstone { return None; }
    let column = Column::new("drawers", "id");
    // The values come from drawer_id_spellings, including its shared UUID expansion.
    Some(StoragePredicate::In(column, spellings))
}
