use super::template_adapter_row_shape_refusal::template_adapter_row_shape_refusal;
use super::TemplateAdapterRow;
use crate::FactExtractionError;
use serde::Deserialize;
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateAdapterTable {
    rows: Vec<TemplateAdapterRow>,
}

#[derive(Deserialize)]
struct TableWire {
    rows: Vec<TemplateAdapterRow>,
}

impl TemplateAdapterTable {
    pub fn new(rows: Vec<TemplateAdapterRow>) -> Result<Self, FactExtractionError> {
        let mut templates = BTreeSet::new();
        for row in &rows {
            if let Some(text) = template_adapter_row_shape_refusal(row) {
                return Err(FactExtractionError::InvalidRequest(text));
            }
            if !templates.insert(row.template.as_str()) {
                return Err(FactExtractionError::InvalidRequest(format!(
                    "template adapter table names {} twice",
                    row.template
                )));
            }
        }
        Ok(Self { rows })
    }

    pub fn from_json(bytes: &[u8]) -> Result<Self, FactExtractionError> {
        let wire: TableWire = serde_json::from_slice(bytes).map_err(|error| {
            FactExtractionError::InvalidRequest(format!("template adapter table: {error}"))
        })?;
        Self::new(wire.rows)
    }

    pub fn rows(&self) -> &[TemplateAdapterRow] {
        &self.rows
    }

    pub fn row(&self, template: &str) -> Option<&TemplateAdapterRow> {
        self.rows.iter().find(|row| row.template == template)
    }
}
