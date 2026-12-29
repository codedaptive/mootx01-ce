use super::*;

impl InboundRows {
    /// The source re-grade an inbound row carries, decided before the write:
    /// the drawer's id when the row is a drawer that sends an `adjectiveBitmap`
    /// and either changes any access field of a held drawer (bits 6-23,
    /// [`fact_source_regrade::triggers`]), or is a drawer this device does not
    /// hold yet whose facts arrived first (a held row whose stored bitmap cannot
    /// be read counts as changed). `None` for any other row. On drawers and
    /// kg_facts a governed column sent under another letter case is refused
    /// first ([`fact_source_regrade::refuse_case_variant_columns`]), and an
    /// `adjectiveBitmap` that is not an Int or Bitmap, whose sensitivity field is
    /// not one of the four tiers, whose trust field is not a declared trust raw,
    /// or that is secret and public together (I-22), is refused
    /// ([`fact_source_regrade::readable_adjective`]). A tunnels row is refused for
    /// an `adjectiveBitmap` sent under another letter case and by the same four
    /// refusals, I-22 included (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Receiver,
    /// Tunnels), and carries no re-grade.
    ///
    /// A drawer not held yet plans a re-grade only when its facts arrived first,
    /// so a new drawer with no facts here costs no transaction. The reads here,
    /// in `device_local_bits` and in `normalized_arrival`, run on `base` before
    /// the write's transaction. That is sound because every engine applies inbound
    /// records one at a time; nothing else writes these rows from a peer in
    /// between, and the re-grade re-reads inside the transaction. A local re-grade
    /// of the source that commits between the arrival read and the fact's insert
    /// is not covered: the fact keeps the access it was filed with until the
    /// source's next re-grade.
    pub(super) fn regrade_plan(&self, t: &str, v: &BTreeMap<String, TypedValue>) -> StorageResult<Option<RegradePlan>> {
        if t != "drawers" && t != "kg_facts" && t != "tunnels" { return Ok(None); }
        fact_source_regrade::refuse_case_variant_columns(t, v)?;
        if t == "tunnels" {
            fact_source_regrade::readable_adjective(v)?;
            return Ok(None);
        }
        let after = fact_source_regrade::readable_adjective(v)?;
        let (Some(after), "drawers", Some(TypedValue::Text(source_id))) = (after, t, v.get("id")) else { return Ok(None) };
        let held = self.base.query("drawers", Some(&crate::id_binding::text_id_eq(
            Column::new("drawers", "id"), source_id)), &[], None, None)?;
        let Some(row) = crate::id_binding::preferred_row(&held, "id", source_id) else {
            // The arrival merge only tightens, so accepted facts that arrived
            // first count too.
            let waiting = fact_source_regrade::covered_facts(source_id, self.base.as_ref(), true)?;
            return Ok((!waiting.is_empty()).then(|| RegradePlan { source_id: source_id.clone(), held: false, prior: None }));
        };
        Ok(match adjective(&row.values) {
            Some(prior) if !fact_source_regrade::triggers(prior, after) => None,
            prior => Some(RegradePlan { source_id: source_id.clone(), held: true, prior }),
        })
    }

    fn regrade(&self, plan: &RegradePlan, rows: &dyn RowStore, audit: &dyn AuditLog, now_ms: i64) -> StorageResult<()> {
        let (estate_uuid, raw) = fact_source_regrade::estate_identity(rows)?;
        let merge: fn(i64, i64) -> i64 = if plan.held { fact_source_regrade::regraded } else { fact_source_regrade::arrived };
        let outcome = fact_source_regrade::apply(&plan.source_id, plan.prior, rows, audit, estate_uuid,
            fact_source_regrade::INBOUND_ACTOR, merge, !plan.held,
            &mut || crate::estate_stamp::estate_stamp(&raw, now_ms))?;
        if let Some(summary) = outcome.summary() {
            eprintln!("[locus_kit] inbound source re-grade: {summary}");
        }
        Ok(())
    }

    fn demote_arrival(&self, demotion: &fact_source_regrade::ArrivalDemotion, rows: &dyn RowStore,
        audit: &dyn AuditLog, now_ms: i64) -> StorageResult<()> {
        let (estate_uuid, raw) = fact_source_regrade::estate_identity(rows)?;
        fact_source_regrade::append_arrival_demotion(demotion, rows, audit, estate_uuid,
            fact_source_regrade::INBOUND_ACTOR, &mut || crate::estate_stamp::estate_stamp(&raw, now_ms))?;
        eprintln!("[locus_kit] inbound fact filed contested: its held source holds stricter access");
        Ok(())
    }

    pub(super) fn follow(&self, plan: Option<&RegradePlan>, demotion: Option<&fact_source_regrade::ArrivalDemotion>,
        rows: &dyn RowStore, audit: &dyn AuditLog, now_ms: i64) -> StorageResult<()> {
        if let Some(plan) = plan { self.regrade(plan, rows, audit, now_ms)?; }
        if let Some(demotion) = demotion { self.demote_arrival(demotion, rows, audit, now_ms)?; }
        Ok(())
    }
}
