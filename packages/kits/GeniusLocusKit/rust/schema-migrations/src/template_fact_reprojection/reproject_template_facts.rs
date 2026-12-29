// The template-fact re-projection pass: pages the canonical rows in fact-id order.

use std::sync::Arc;

use fact_extraction_kit::FactTemplateLibrary;
use persistence_kit::{Column, OrderClause, Storage, StoragePredicate, TypedValue};
use crate::require_schema_upgrade_admission;
use persistence_kit_schema_migrations::SchemaUpgradeAdmission;

use super::failure::failure;
use super::reproject::reproject;
use super::{TemplateFactReprojectionError, TemplateFactReprojectionReport};

/// Rows read per page, in fact-id order.
const PAGE_SIZE: usize = 256;
const CANONICAL: &str = "kg_fact_canonical_values";

pub fn reproject_template_facts(storage: Arc<dyn Storage>, admission: Option<&SchemaUpgradeAdmission>, library: &FactTemplateLibrary)
    -> Result<TemplateFactReprojectionReport, TemplateFactReprojectionError> {
    require_schema_upgrade_admission(admission)?;
    let mut report = TemplateFactReprojectionReport::default();
    let rows = storage.row_store();
    let mut after: Option<String> = None;
    loop {
        let predicate = after.clone().map(|id| StoragePredicate::Gt(Column::new(CANONICAL, "fact_id"), TypedValue::Text(id)));
        let page = rows.query(CANONICAL, predicate.as_ref(),
            &[OrderClause::ascending(Column::new(CANONICAL, "fact_id"))], Some(PAGE_SIZE), None).map_err(failure)?;
        for row in &page {
            let Some(TypedValue::Text(fact_id)) = row.get("fact_id") else { continue };
            after = Some(fact_id.clone());
            reproject(row, fact_id, &storage, library, &mut report)?;
        }
        if page.len() < PAGE_SIZE {
            return Ok(report);
        }
    }
}
