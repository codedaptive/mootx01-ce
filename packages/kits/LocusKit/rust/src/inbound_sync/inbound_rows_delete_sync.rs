use super::*;

impl InboundRows {
    pub(super) fn guarded_delete_sync(&self, t: &str, p: &StoragePredicate) -> StorageResult<usize> {
        if t != "drawers" { return self.base.delete_sync(t, p); }
        let now_ms = (self.now)();
        let apply = |rows: &dyn RowStore, audit: &dyn AuditLog, ledger_present: bool| -> StorageResult<usize> {
            refuse_erase_of_ever_accepted(p, rows, audit)?;
            for (id, stamp) in &self.tombstone_ledger_entries(p, rows, ledger_present, now_ms)? {
                crate::record_erasure::record_erasure(rows, id, *stamp)?;
            }
            rows.delete_sync(t, p)
        };
        match &self.scope {
            InboundScope::Direct(owner) => {
                let ledger_present = owner.table_exists(ERASURE_LEDGER)?;
                let mut deleted = 0;
                owner.transaction(IsolationLevel::Serializable, &mut |txn| {
                    deleted = apply(txn.row_store().as_ref(), txn.audit_log().as_ref(), ledger_present)?;
                    Ok(())
                })?;
                Ok(deleted)
            }
            InboundScope::Transaction(ledger) => apply(self.base.as_ref(), self.audit.as_ref(), ledger.clone()?),
        }
    }

    fn tombstone_ledger_entries(&self, predicate: &StoragePredicate, rows: &dyn RowStore, ledger_present: bool, now_ms: i64)
        -> StorageResult<Vec<(String, substrate_types::hlc::HLC)>> {
        let mut gone = Vec::new();
        for row in rows.query("drawers", Some(predicate), &[], None, None)? {
            if !gone_here(&row.values) { continue; }
            let id = ledger_id(&row.values)?;
            if !gone.contains(&id) { gone.push(id); }
        }
        let mut entries = Vec::new();
        for id in gone {
            if let Some(entry) = self.peer_erase_entry(Some(&id), rows, ledger_present, now_ms)? { entries.push(entry); }
        }
        Ok(entries)
    }
}
