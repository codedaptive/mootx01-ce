use std::collections::BTreeMap;

use persistence_kit::*;
use locus_kit::fact_source_regrade::LatticeAnchor;
use crate::LocusKitSchemaUpgradeError;
use persistence_kit_schema_migrations::{SchemaUpgradeAdmission, SchemaUpgradeNotAdmitted};

use locus_kit::access_field_repair::{declared, fileable, reason, Counts, ACTOR, VERB};
use locus_kit::fact_source_regrade::{bits, estate_identity, fact_event, text};

const TABLES: [(&str, &str); 3] = [("drawers", "provenance"), ("kg_facts", "provenanceBitmap"), ("tunnels", "provenanceBitmap")];

pub fn repair_locus_kit_access_fields(
    storage: &dyn Storage,
    admission: Option<&SchemaUpgradeAdmission>,
    now_ms: i64,
) -> Result<Counts, LocusKitSchemaUpgradeError> {
    if admission.is_none() {
        return Err(LocusKitSchemaUpgradeError::NotAdmitted(SchemaUpgradeNotAdmitted));
    }
    locus_kit::schema::open_current(storage, false).map_err(LocusKitSchemaUpgradeError::LocusKit)?;
    let mut counts = Counts::default();
    storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        counts = Counts::default();
        let rows = txn.row_store();
        let audit = txn.audit_log();
        let (estate_uuid, raw) = estate_identity(rows.as_ref())?;
        for (table, provenance_column) in TABLES {
            let stored = rows.query(table, None,
                &[OrderClause::new(Column::new(table, "id"), OrderDirection::Ascending)], None, None)?;
            let mut written = 0usize;
            for row in stored {
                let prior = bits(row.get("adjectiveBitmap"));
                let after = declared(prior);
                let id = text(row.get("id"));
                if after == prior {
                    continue;
                }
                let operational = bits(row.get("operationalBitmap"));
                let provenance = bits(row.get(provenance_column));
                if !fileable(after, operational, provenance) {
                    counts.forbidden_combinations += 1;
                }
                let anchor = LatticeAnchor::udc_qid(&text(row.get("udcCode")), &text(row.get("wikidataQID")));
                let values = BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Bitmap(after))]);
                rows.update(table, values, &StoragePredicate::Eq(Column::new(table, "id"), TypedValue::Text(id.clone())))?; // id-binding: stored-row key
                audit.append(fact_event(estate_uuid, &id, locus_kit::estate_stamp(&raw, now_ms)?, VERB, (prior, operational, provenance),
                    (after, operational, provenance), anchor, ACTOR,
                    reason(prior, table)))?;
                written += 1;
            }
            match table {
                "drawers" => counts.drawers = written,
                "kg_facts" => counts.kg_facts = written,
                _ => counts.tunnels = written,
            }
        }
        if counts.forbidden_combinations > 0 {
            eprintln!("[locus_kit] access-field repair: {} repaired row(s) now fail a forbidden combination or carry an undeclared state",
                counts.forbidden_combinations);
        }
        Ok(())
    })?;
    Ok(counts)
}
