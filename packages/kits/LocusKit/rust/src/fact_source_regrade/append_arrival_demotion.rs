use super::*;

/// The demotion event of an accepted fact filed contested on arrival
/// ([`normalized_arrival`]), appended in the transaction that wrote the row. It
/// records the bitmap the peer sent as before and the row as filed as after.
/// The access merge itself writes no event, as for any arrival.
pub fn append_arrival_demotion(demotion: &ArrivalDemotion, rows: &dyn RowStore, audit: &dyn AuditLog,
    estate_uuid: uuid::Uuid, actor: &str, stamp: &mut dyn FnMut() -> StorageResult<HLC>) -> StorageResult<()> {
    let Some(row) = rows
        .query("kg_facts", Some(&StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text(demotion.fact_id.clone()))), &[], Some(1), None)?
        .into_iter()
        .next()
    else { return Ok(()) };
    let source = source_row(&demotion.source_id, rows)?;
    let anchor = LatticeAnchor::udc_qid(&text(source.as_ref().and_then(|s| s.get("udcCode"))),
        &text(source.as_ref().and_then(|s| s.get("wikidataQID"))));
    let operational = bits(row.get("operationalBitmap"));
    let provenance = bits(row.get("provenanceBitmap"));
    audit.append(demotion_event(estate_uuid, &demotion.fact_id, stamp()?, (demotion.sent, operational, provenance),
        (bits(row.get("adjectiveBitmap")), operational, provenance), anchor, actor,
        demotion_reason(&demotion.source_id, None, 0))?)?;
    Ok(())
}
