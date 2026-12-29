use super::*;

/// The inbound row with its device-local bits set from what this device knows
/// and, on a drawer, the vault-class bit 30 kept when held and added when the
/// vault-import rule matches (a carried privacy bit, not a device-local one; see
/// the module doc). `rows` is the row store the write lands in, read for the
/// stored drawer.
pub fn device_local_bits(
    table: &str,
    values: BTreeMap<String, TypedValue>,
    rows: &dyn RowStore,
) -> StorageResult<BTreeMap<String, TypedValue>> {
    match table {
        "drawers" => drawer(values, rows),
        "kg_facts" => fact(values),
        _ => Ok(values),
    }
}

fn drawer(mut values: BTreeMap<String, TypedValue>, rows: &dyn RowStore) -> StorageResult<BTreeMap<String, TypedValue>> {
    let incoming = readable(values.get("operationalBitmap"))?;
    let Some(id) = values.get("id").cloned() else { return Ok(values) };
    let column = Column::new("drawers", "id");
    let id_text = crate::id_binding::storage_id_text(Some(&id));
    let predicate = match &id_text {
        Some(text) => crate::id_binding::text_id_eq(column, text),
        None => StoragePredicate::Eq(column, id),
    };
    let candidates = rows.query("drawers", Some(&predicate), &[], None, None)?;
    let row = match id_text {
        Some(text) => crate::id_binding::preferred_row(&candidates, "id", &text).cloned(),
        None => candidates.into_iter().next(),
    };
    let current = row.as_ref().and_then(|row| bits(row.get("operationalBitmap")));
    let same_content = row.as_ref().is_some_and(|row| values.get("content").map_or(true, |c| row.get("content") == Some(c)));
    // The vault-import rule's actor: the sent `addedBy`, else the stored row's.
    let stored_actor = text(row.as_ref().and_then(|row| row.get("addedBy")));
    let actor = text(values.get("addedBy")).or_else(|| stored_actor.clone());
    // A stored row the rule matches (its own bits and actor) is vault import
    // whatever the peer now sends: a write may add the mark, never move a row
    // out of the rule by changing the actor or the channel.
    let stored_matches = current.is_some_and(|bits| crate::vault_import_rule::matches(bits, stored_actor.as_deref()));
    let ever_accepted = ever_accepted_mark(
        current,
        bits(values.get("adjectiveBitmap")),
        row.as_ref().and_then(|row| bits(row.get("adjectiveBitmap"))),
    );
    let Some(incoming) = incoming else {
        // No bits sent: the stored bits stay, except that changed content owes
        // the work again, a stored bitmap that matches the vault-import rule
        // gains bit 30, and an accepted state marks bit 31. A new row takes
        // the column default, or bit 31 alone when it arrives accepted.
        if let Some(current) = current {
            let kept = mark_vault_import(if same_content { current } else { current & !DRAWER_MASK }, actor.as_deref(), stored_matches)
                | ever_accepted;
            if kept != current {
                values.insert("operationalBitmap".into(), TypedValue::Bitmap(kept));
            }
        } else if ever_accepted != 0 {
            values.insert("operationalBitmap".into(), TypedValue::Bitmap(ever_accepted));
        }
        return Ok(values);
    };
    // Content kind: bits 6-11 (`Drawer::content_kind`).
    let kept = match current {
        Some(current) if same_content && (current >> 6) & 63 == (incoming >> 6) & 63 => current & DRAWER_MASK,
        _ => 0,
    };
    // A held vault-class mark (bit 30) is never cleared by a peer.
    let held_vault_class = current.unwrap_or(0) & DrawerFeatureFlags::IS_VAULT_CLASS;
    let derived = mark_vault_import((incoming & !DRAWER_MASK) | kept | held_vault_class, actor.as_deref(), stored_matches)
        | ever_accepted;
    Ok(echo(values, derived))
}

/// Bit 31 (`DrawerFeatureFlags::EVER_ACCEPTED`) when the stored row holds it,
/// or the incoming or the stored state is accepted; otherwise 0. A peer can add
/// the mark, never clear it.
fn ever_accepted_mark(held: Option<i64>, incoming_adjective: Option<i64>, stored_adjective: Option<i64>) -> i64 {
    let mark = DrawerFeatureFlags::EVER_ACCEPTED;
    let accepted = RowState::Accepted as i64;
    let accepted_state = |adjective: Option<i64>| adjective.is_some_and(|a| a & 0x3F == accepted);
    if held.unwrap_or(0) & mark != 0 || accepted_state(incoming_adjective) || accepted_state(stored_adjective) {
        mark
    } else {
        0
    }
}

/// `bitmap` with bit 30 set when the stored row matched the vault-import rule
/// or `bitmap` matches it for `actor` ([`crate::vault_import_rule::matches`]);
/// otherwise unchanged.
fn mark_vault_import(bitmap: i64, actor: Option<&str>, stored_matches: bool) -> i64 {
    if stored_matches || crate::vault_import_rule::matches(bitmap, actor) {
        bitmap | DrawerFeatureFlags::IS_VAULT_CLASS
    } else {
        bitmap
    }
}

/// The text of a column value; `None` for any other type or an absent one.
fn text(value: Option<&TypedValue>) -> Option<String> {
    match value {
        Some(TypedValue::Text(text)) => Some(text.clone()),
        _ => None,
    }
}

fn fact(values: BTreeMap<String, TypedValue>) -> StorageResult<BTreeMap<String, TypedValue>> {
    let Some(incoming) = readable(values.get("operationalBitmap"))? else { return Ok(values) };
    let retired = !declared_state_raws::is_currently_believed(
        bits(values.get("adjectiveBitmap")).unwrap_or(0) & 0x3F,
    );
    let derived = if retired {
        incoming | KGFact::FACT_VECTORS_INDEXED_FLAG
    } else {
        incoming & !KGFact::FACT_VECTORS_INDEXED_FLAG
    };
    Ok(echo(values, derived))
}

/// The sent bitmap: `None` when none was sent; refused when it is not an Int or
/// Bitmap (the error carries the type, never the peer's value).
fn readable(sent: Option<&TypedValue>) -> StorageResult<Option<i64>> {
    match sent {
        None => Ok(None),
        Some(value) => bits(Some(value)).map(Some).ok_or_else(|| StorageError::TypeMismatch {
            column: "operationalBitmap".into(),
            expected: ColumnType::Bitmap,
            actual: value.type_description().into(),
        }),
    }
}

/// The derived bitmap written back in the variant the peer sent.
fn echo(mut values: BTreeMap<String, TypedValue>, derived: i64) -> BTreeMap<String, TypedValue> {
    let value = if matches!(values.get("operationalBitmap"), Some(TypedValue::Int(_))) {
        TypedValue::Int(derived)
    } else {
        TypedValue::Bitmap(derived)
    };
    values.insert("operationalBitmap".into(), value);
    values
}
