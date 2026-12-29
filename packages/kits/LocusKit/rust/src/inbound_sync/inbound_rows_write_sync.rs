use super::*;

impl InboundRows {
    pub(super) fn write_sync(&self, t: &str, v: BTreeMap<String, TypedValue>,
        write: &dyn Fn(&dyn RowStore, BTreeMap<String, TypedValue>) -> StorageResult<RowHandle>) -> StorageResult<RowHandle> {
        let plan = self.regrade_plan(t, &v)?;
        let erased = expunged_drawer(t, &v);
        let ledger_id = match &erased { Some(_) => Some(ledger_id(&v)?), None => None };
        let drawer_ids = drawer_id_spellings(t, &v);
        let v = device_local_bits(t, v, self.base.as_ref())?;
        let (v, demotion) = fact_source_regrade::normalized_arrival(t, v, self.base.as_ref())?;
        if t != "drawers" && plan.is_none() && demotion.is_none() { return write(self.base.as_ref(), v); }
        let now_ms = (self.now)();
        let drawer = t == "drawers";
        let apply = |rows: &dyn RowStore, audit: &dyn AuditLog, ledger_present: bool, v: BTreeMap<String, TypedValue>|
            -> StorageResult<RowHandle> {
            if let Some(ids) = &drawer_ids {
                refuse_write_to_erased(ids, rows, ledger_present)?;
            }
            if let Some(erased) = &erased {
                refuse_erase_of_ever_accepted(erased, rows, audit)?;
            }
            if let Some((id, stamp)) = self.peer_erase_entry(ledger_id.as_deref(), rows, ledger_present, now_ms)? {
                crate::record_erasure::record_erasure(rows, &id, stamp)?;
            }
            let handle = write(rows, v)?;
            self.follow(plan.as_ref(), demotion.as_ref(), rows, audit, now_ms)?;
            Ok(handle)
        };
        match &self.scope {
            InboundScope::Direct(owner) => {
                let ledger_present = drawer && owner.table_exists(ERASURE_LEDGER)?;
                let mut handle = None;
                owner.transaction(IsolationLevel::Serializable, &mut |txn| {
                    handle = Some(apply(txn.row_store().as_ref(), txn.audit_log().as_ref(), ledger_present, v.clone())?);
                    Ok(())
                })?;
                handle.ok_or_else(|| StorageError::TransactionEnded { detail: "inbound sync write wrote no row".into() })
            }
            InboundScope::Transaction(ledger) => {
                let ledger_present = drawer && ledger.clone()?;
                apply(self.base.as_ref(), self.audit.as_ref(), ledger_present, v)
            }
        }
    }

    pub(super) fn peer_erase_entry(&self, id: Option<&str>, rows: &dyn RowStore, ledger_present: bool, now_ms: i64)
        -> StorageResult<Option<(String, substrate_types::hlc::HLC)>> {
        let Some(id) = id else { return Ok(None) };
        if !ledger_present { return Ok(None); }
        let probe = crate::id_binding::text_id_eq(Column::new(ERASURE_LEDGER, "drawer_id"), id);
        if !rows.query(ERASURE_LEDGER, Some(&probe), &[], Some(1), None)?.is_empty() { return Ok(None); }
        let raw = match fact_source_regrade::estate_identity(rows) {
            Ok((_, raw)) => raw,
            Err(StorageError::ConstraintViolation { .. }) =>
                return Err(StorageError::ConstraintViolation { detail: ERASE_LEDGER_NO_ESTATE_REFUSAL.to_string() }),
            Err(error) => return Err(error),
        };
        Ok(Some((id.to_string(), crate::estate_stamp::estate_stamp(&raw, now_ms)?)))
    }
}
