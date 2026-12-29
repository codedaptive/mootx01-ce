//! Over 150 lines: `apply_record` is one function; splitting it would add functions.

use super::*;

/// Apply one inbound SyncRecord to local storage per event kind and conflict policy.
///
/// The sync HLC is stored in `_fed_sync_meta` (a per-engine side table), not in
/// the application row's `_syncHLC` column. The side-table entry survives
/// hard-deletes, blocking stale resurrections for rows that were previously
/// deleted.
///
/// Dispatch order: tombstone first (sync_deleted == Some(true) || Delete event),
/// then Insert/Update via conflict policy. Each arm is a short operation.
pub(super) fn apply_record(
    record: &SyncRecord,
    synced_table: &SyncedTable,
    storage: &Arc<dyn Storage>,
) -> Result<(), ApplyFailure> {
    let row_store = storage.row_store();
    let predicate = StoragePredicate::In(
        Column::new(record.table.clone(), synced_table.primary_key_column.clone()),
        vec![TypedValue::Uuid(record.row_key), TypedValue::Text(record.row_key.to_string()),
            TypedValue::Text(record.row_key.to_string().to_uppercase())],
    );

    // Tombstone path: dispatches on conflict policy, gates via LWW, persists
    // delete HLC in _fed_sync_meta after hard-delete.
    let is_tombstone = record.sync_deleted == Some(true) || record.event == SyncEventKind::Delete;
    if is_tombstone {
        let deletion_policy = if synced_table.conflict_policy == ConflictPolicy::AppendOnly && synced_table.allows_tombstones {
            ConflictPolicy::LastWriterWinsByHLC
        } else { synced_table.conflict_policy };
        match deletion_policy {
            ConflictPolicy::AppendOnly => {
                // Append-only tables are write-once; silently reject remote deletes.
            }
            ConflictPolicy::LocalWins => {
                // Local state is authoritative; silently reject remote deletes.
            }
            ConflictPolicy::RemoteWins => {
                // Remote delete wins unconditionally, in one transaction so a
                // wrapper that splits the delete per matched row (GLK's
                // DerivationSyncStorage) commits all of it or none. A storage
                // refusal (LocusKit's S-3 seam refuses a peer's erase of a drawer
                // this device holds as ever accepted) is returned, so the pull
                // loop counts the record as a conflict. The storage error is
                // classified by `ApplyFailure::from_storage`, as every arm's
                // applying write is; the pull loop only counts it.
                storage
                    .transaction(IsolationLevel::Serializable, &mut |txn| {
                        txn.row_store().delete_sync(&record.table, &predicate).map(|_| ())
                    })
                    .map_err(ApplyFailure::from_storage)?;
                // Purge skew-queue entries whose HLC predates this tombstone.
                // remoteWins applies without an HLC gate; purge all older-HLC skew entries
                // since they would be overridden by this delete on replay.
                let _ = fed_skew_delete_older_than(
                    &row_store, &record.table, &record.row_key, record.hlc);
            }
            ConflictPolicy::LastWriterWinsByHLC => {
                // HLC gate: a delete older than a LIVE side-table HLC is stale and
                // must not remove the newer local row. A TOMBSTONE stamp records a
                // local delete at that HLC, not that the row is gone (the outbound
                // observer stamps it when it records a local delete event), so an older
                // incoming delete applies, removing a row still present; the
                // stamp written below keeps the larger of the two HLCs.
                let incoming: HLC = record.hlc.into();
                if let Some(local_hlc) = read_fed_sync_hlc(&row_store, &record.table, &record.row_key)? {
                    if incoming < local_hlc
                        && read_fed_tombstone_hlc(&row_store, &record.table, &record.row_key)?.is_none()
                    {
                        return Ok(()); // stale delete — local row is newer
                    }
                }
                // The hard-delete and the tombstone-HLC bookkeeping write commit as
                // ONE transaction. A crash or kill between them could leave the row
                // deleted with no tombstone HLC recorded, defeating the stale-resurrect
                // guard: a later stale insert would find `local_hlc == None` and
                // resurrect the row.
                //
                // A failed or refused delete returns out of the block, so nothing
                // in it commits: the tombstone HLC is written only for a delete
                // that applied, and the pull loop counts the record as a
                // conflict. The refusal that matters is LocusKit's S-3 seam: a
                // peer's erase of a drawer this device holds as ever accepted
                // (LOCUSKIT_SPEC § S-3).
                storage
                    .transaction(IsolationLevel::Serializable, &mut |txn| {
                        let txn_row_store = txn.row_store();
                        txn_row_store.delete_sync(&record.table, &predicate)?;
                        // Persist tombstone HLC in side table after hard-delete.
                        // WHY: without this a stale insert arriving later would find
                        // local_hlc = None and be accepted, resurrecting the deleted row.
                        // The stamp is re-read inside the transaction and the larger
                        // of it and the incoming HLC is written, so a delete applied
                        // under a newer local tombstone never lowers that tombstone
                        // (the FieldLevelLWW arm writes its delete's HLC as is).
                        // A failed re-read aborts the transaction: read as "no
                        // tombstone" it would lower the stamp. The error is mapped
                        // to `BackendError`, so `from_storage` gives `Failed` (not
                        // `Refused`) and a held record stays queued.
                        let tombstone_hlc = read_fed_tombstone_hlc(
                            &txn_row_store, &record.table, &record.row_key,
                        )
                        .map_err(|error| StorageError::BackendError { underlying: error.to_string() })?
                        .map_or(incoming, |local| local.max(incoming));
                        write_fed_tombstone_hlc(
                            &txn_row_store,
                            &record.table,
                            &record.row_key,
                            tombstone_hlc,
                        )
                        .map_err(box_err_to_storage_err)?;
                        Ok(())
                    })
                    .map_err(ApplyFailure::from_storage)?;
                // Purge skew-queue entries whose HLC predates this delete's HLC.
                // The delete passed the LWW gate; older-HLC skew entries are already
                // superseded (a held upsert would be rejected on replay by the upsert
                // gate; a held delete would replay as a no-op on the deleted row).
                // Remains outside the transaction — a separate, already best-effort
                // storage-reclaim concern, not part of the value+HLC correctness gate.
                let _ = fed_skew_delete_older_than(
                    &row_store, &record.table, &record.row_key, record.hlc);
            }
            ConflictPolicy::FieldLevelLWW => {
                // Tombstone interplay (edit-beats-delete): the tombstone wins only
                // when its HLC is >= ALL local per-column HLCs. If even one column
                // was written more recently than the tombstone, the row was edited
                // after the delete — the edit wins and the row is preserved.
                // An empty local column HLC map means no column-grain edits exist;
                // tombstone wins unconditionally (row never written under fieldLevelLWW).
                let local_col_hlcs = read_fed_column_hlcs(&row_store, &record.table, &record.row_key)?;
                if tombstone_wins(record.hlc, &local_col_hlcs) {
                    // The hard-delete, the column-HLC side-table clear, and the
                    // row-grain tombstone-HLC write commit as ONE transaction. A
                    // crash or kill between any two of them could leave a deleted row
                    // with stale column-HLC entries still on record, or with no
                    // tombstone HLC in `_fed_sync_meta` (defeating the stale-resurrect
                    // guard).
                    //
                    // A failed or refused delete returns out of the block, so
                    // nothing in it commits and the pull loop counts the record as
                    // a conflict (LocusKit's S-3 seam). The
                    // column-HLC clear stays best-effort. Where a failed clear
                    // leaves the transaction open (SQLite after an ordinary error,
                    // InMemory) it is tolerated; where it ends the transaction
                    // (PostgreSQL always, SQLite after a full disk or I/O error)
                    // the next write and the COMMIT fail with `TransactionEnded`
                    // and nothing in the block commits (PERSISTENCEKIT_SPEC B-2c).
                    storage
                        .transaction(IsolationLevel::Serializable, &mut |txn| {
                            let txn_row_store = txn.row_store();
                            txn_row_store.delete_sync(&record.table, &predicate)?;
                            // Clear column HLC side-table entries: the row is gone, and stale
                            // column entries would confuse a future re-insert under fieldLevelLWW.
                            let _ = clear_fed_column_hlcs(&txn_row_store, &record.table, &record.row_key);
                            // Persist tombstone HLC in _fed_sync_meta to block stale
                            // resurrections from older records arriving later.
                            write_fed_tombstone_hlc(
                                &txn_row_store,
                                &record.table,
                                &record.row_key,
                                record.hlc.into(),
                            )
                            .map_err(box_err_to_storage_err)?;
                            Ok(())
                        })
                        .map_err(ApplyFailure::from_storage)?;
                    // Purge skew-queue entries whose HLC predates this tombstone.
                    // The tombstone won the edit-beats-delete gate; older-HLC skew entries
                    // are already superseded and would lose again on replay.
                    // Remains outside the transaction — see the identical note in the
                    // LastWriterWinsByHLC tombstone arm above.
                    let _ = fed_skew_delete_older_than(
                        &row_store, &record.table, &record.row_key, record.hlc);
                }
                // If tombstone_wins returns false, a local column HLC is strictly
                // greater than the tombstone — edit-beats-delete; keep the row.
            }
        }
        return Ok(());
    }

    // Normal (non-tombstone) Insert/Update path.
    match record.event {
        SyncEventKind::Insert | SyncEventKind::Update => {
            let raw_values: BTreeMap<String, TypedValue> = record
                .values
                .as_ref()
                .map(|v| v.clone().into_typed())
                .transpose()?
                .unwrap_or_default();

            // Inbound projection: drop excluded columns before
            // the conflict-policy switch. A peer on a different manifest version may
            // send columns this manifest marks excluded. Writing them would overwrite
            // locally-computed derived values with stale remote copies.
            let mut values: BTreeMap<String, TypedValue> = if !synced_table.excluded_columns.is_empty() {
                let dropped: Vec<_> = raw_values
                    .keys()
                    .filter(|k| synced_table.excluded_columns.contains(*k))
                    .cloned()
                    .collect();
                if !dropped.is_empty() {
                    // No logging dependency in the crate, so this uses eprintln.
                    eprintln!(
                        "[ConvergenceKit] inbound projection: dropping {} excluded column(s) for table '{}': {}",
                        dropped.len(),
                        synced_table.name,
                        dropped.join(", ")
                    );
                }
                raw_values
                    .into_iter()
                    .filter(|(k, _)| !synced_table.excluded_columns.contains(k))
                    .collect()
            } else {
                raw_values
            };

            let primary_key = values.get(&synced_table.primary_key_column).cloned()
                .unwrap_or(TypedValue::Uuid(record.row_key));
            let matches = match &primary_key {
                TypedValue::Uuid(id) => *id == record.row_key,
                TypedValue::Text(id) => !id.is_empty()
                    && persistence_kit::deterministic_row_key(id) == record.row_key,
                _ => false,
            };
            if !matches {
                // A payload whose primary key disagrees with the transport key.
                return Err(ApplyFailure::Failed);
            }
            values.insert(synced_table.primary_key_column.clone(), primary_key.clone());
            let payload_predicate = payload_row_predicate(
                &record.table, &synced_table.primary_key_column, record.row_key, &primary_key,
            );
            match synced_table.conflict_policy {
                ConflictPolicy::AppendOnly => {
                    // Every appendOnly table is insert-if-absent (SPEC B-4,
                    // Playground Rule 2): a remote record never updates a held
                    // row. A tombstone-allowing table first refuses an incoming
                    // HLC at or below the recorded sync HLC, so a re-insert that
                    // predates a delete stays deleted.
                    if synced_table.allows_tombstones {
                        if let Some(local) = read_fed_sync_hlc(&row_store, &record.table, &record.row_key)? {
                            let incoming: HLC = record.hlc.into();
                            if incoming <= local { return Ok(()); }
                        }
                    }
                    // A held row writes nothing and counts as pulled, whether the
                    // incoming values match it or not. A read error is a
                    // TransportFailure, so it surfaces as ApplyFailure::Failed,
                    // never as a storage refusal: pull counts it as a conflict,
                    // and skew replay keeps the record queued.
                    let existing = row_store
                        .query(&record.table, Some(&payload_predicate), &[], Some(1), None)
                        .map_err(|e| SyncError::TransportFailure { detail: e.to_string() })?;
                    if !existing.is_empty() { return Ok(()); }
                    // A plain insert, never an upsert. With tombstones it commits
                    // with its sync HLC in one transaction, so a later record for
                    // this row in the same pull gates on it. A local insert that
                    // lands between the read above and this write still makes
                    // insert_sync fail with DuplicateKey (the transaction returns
                    // the block's error after rollback, and the stamp is never
                    // reached): one conflict, and the local row is never
                    // overwritten.
                    if synced_table.allows_tombstones {
                        storage
                            .transaction(IsolationLevel::Serializable, &mut |txn| {
                                let txn_row_store = txn.row_store();
                                txn_row_store.insert_sync(&record.table, values.clone())?;
                                write_fed_sync_hlc(
                                    &txn_row_store,
                                    &record.table,
                                    &record.row_key,
                                    record.hlc.into(),
                                )
                                .map_err(box_err_to_storage_err)?;
                                Ok(())
                            })
                            .map_err(ApplyFailure::from_storage)?;
                    } else {
                        row_store
                            .insert_sync(&record.table, values)
                            .map_err(ApplyFailure::from_storage)?;
                    }
                }
                ConflictPolicy::LastWriterWinsByHLC => {
                    // Read HLC from _fed_sync_meta side table, not from the row.
                    // The side-table entry exists even after a delete (tombstone HLC),
                    // so a stale resurrect for a previously-deleted row is also gated.
                    if let Some(local_hlc) = read_fed_sync_hlc(&row_store, &record.table, &record.row_key)? {
                        let incoming: HLC = record.hlc.into();
                        if incoming < local_hlc {
                            return Ok(()); // stale inbound — local (or tombstone) is newer
                        }
                    }
                    // The value upsert and the sync-HLC bookkeeping write commit as
                    // ONE transaction. A crash or kill between them could leave a
                    // committed value row with a stale (or missing) `_fed_sync_meta`
                    // HLC, letting a later stale edit silently overwrite the newer
                    // value.
                    //
                    // Apply WITHOUT embedding _syncHLC in the row. HLC lives
                    // in _fed_sync_meta, not in the application row column.
                    let values_for_write = values.clone();
                    storage
                        .transaction(IsolationLevel::Serializable, &mut |txn| {
                            let txn_row_store = txn.row_store();
                            txn_row_store.upsert_sync(
                                &record.table,
                                values_for_write.clone(),
                                &[synced_table.primary_key_column.clone()],
                            )?;
                            // Persist HLC in side table (is_deleted = 0, live row).
                            write_fed_sync_hlc(
                                &txn_row_store,
                                &record.table,
                                &record.row_key,
                                record.hlc.into(),
                            )
                            .map_err(box_err_to_storage_err)?;
                            Ok(())
                        })
                        .map_err(ApplyFailure::from_storage)?;
                }
                ConflictPolicy::RemoteWins => {
                    row_store
                        .upsert_sync(&record.table, values, &[synced_table.primary_key_column.clone()])
                        .map_err(ApplyFailure::from_storage)?;
                }
                ConflictPolicy::LocalWins => {
                    let count = row_store
                        .count(&record.table, Some(&payload_predicate))
                        .map_err(|e| SyncError::TransportFailure { detail: e.to_string() })?;
                    if count == 0 {
                        row_store
                            .insert_sync(&record.table, values)
                            .map_err(ApplyFailure::from_storage)?;
                    }
                }
                ConflictPolicy::FieldLevelLWW => {
                    // Reject a stale edit that predates a recorded row-grain
                    // tombstone; see read_fed_tombstone_hlc's doc comment for the
                    // rationale. Strict `<` matches the existing
                    // LastWriterWinsByHLC gates elsewhere in this function.
                    let incoming_hlc: HLC = record.hlc.into();
                    if let Some(tombstone_hlc) = read_fed_tombstone_hlc(&row_store, &record.table, &record.row_key)? {
                        if incoming_hlc < tombstone_hlc {
                            return Ok(()); // stale-before-tombstone edit — row stays deleted, no resurrection
                        }
                    }

                    // A present map protects a held row's stamped columns absent
                    // from it. An absent row instead takes the full body against an
                    // empty map, replacing any stamps left after a tombstone clear
                    // failed. Only an omitted wire map uses row-grain stamping.
                    // The existence read, merge, required absent-row stamp clear,
                    // value upsert and both HLC writes share one transaction.
                    // A failed decision read must not become an applying-write refusal.
                    let mut apply_read_failed = false;
                    storage
                        .transaction(IsolationLevel::Serializable, &mut |txn| {
                            let txn_row_store = txn.row_store();
                            let held_row = txn_row_store
                                .query(&record.table, Some(&payload_predicate), &[], Some(1), None)
                                .map_err(|error| {
                                    apply_read_failed = true;
                                    error
                                })?
                                .into_iter()
                                .next();
                            let local_col_hlcs = if held_row.is_some() {
                                read_fed_column_hlcs(&txn_row_store, &record.table, &record.row_key)
                                    .map_err(|error| {
                                        apply_read_failed = true;
                                        StorageError::BackendError { underlying: error.to_string() }
                                    })?
                            } else {
                                ColumnHLCMap::default()
                            };
                            let (columns_to_apply, updated_col_hlcs) = field_lww_merge(
                                values.clone(), record.column_hlcs.as_ref(), record.hlc, &local_col_hlcs,
                            );
                            if !columns_to_apply.is_empty() {
                                if held_row.is_none() {
                                    // Recreated rows must not inherit stamps from a deleted row.
                                    clear_fed_column_hlcs(&txn_row_store, &record.table, &record.row_key)
                                        .map_err(box_err_to_storage_err)?;
                                }
                                // Keeping local non-winners also supplies NOT NULL columns
                                // required by the upsert's insert side before conflict handling.
                                let mut values_for_write = held_row.map(|row| row.values).unwrap_or_default();
                                values_for_write.extend(columns_to_apply);
                                values_for_write.insert(synced_table.primary_key_column.clone(), primary_key.clone());
                                txn_row_store.upsert_sync(
                                    &record.table,
                                    values_for_write,
                                    &[synced_table.primary_key_column.clone()],
                                )?;
                                // Persist updated column HLCs to side table so the next
                                // inbound apply can read them for its own column-grain gate.
                                write_fed_column_hlcs(&txn_row_store, &record.table, &record.row_key, &updated_col_hlcs)
                                    .map_err(box_err_to_storage_err)?;
                            }
                            // Update the row-grain sync HLC in _fed_sync_meta with the
                            // incoming row HLC. The tombstone path uses the column-grain
                            // side table (not this value) for its own gate; this update
                            // keeps _fed_sync_meta current for any code that may query it
                            // independently (e.g. observability, GC).
                            write_fed_sync_hlc(
                                &txn_row_store,
                                &record.table,
                                &record.row_key,
                                record.hlc.into(),
                            )
                            .map_err(box_err_to_storage_err)?;
                            Ok(())
                        })
                        .map_err(|error| {
                            if apply_read_failed {
                                ApplyFailure::Failed
                            } else {
                                ApplyFailure::from_storage(error)
                            }
                        })?;
                }
            }
        }
        // Delete is handled by the tombstone path above; this arm is unreachable
        // when is_tombstone dispatches correctly.
        SyncEventKind::Delete => {}
    }
    Ok(())
}
