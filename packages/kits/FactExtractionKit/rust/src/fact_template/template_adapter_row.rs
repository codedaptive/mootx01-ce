use super::template_adapter_row_shape_refusal::template_adapter_row_shape_refusal;
use super::{AdapterAssignmentCause, TemplateAdapterPick};
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(try_from = "RowWire")]
pub struct TemplateAdapterRow {
    pub template: String,
    pub adapter_id: Option<String>,
    pub pick: TemplateAdapterPick,
}

#[derive(Deserialize)]
struct RowWire {
    template: String,
    #[serde(default)]
    adapter: Option<String>,
    #[serde(flatten)]
    pick: PickWire,
}

#[derive(Deserialize)]
#[serde(tag = "picked", rename_all = "snake_case")]
enum PickWire {
    Base,
    Measured,
    Assigned { cause: AdapterAssignmentCause },
}

impl TryFrom<RowWire> for TemplateAdapterRow {
    type Error = String;

    fn try_from(wire: RowWire) -> Result<Self, Self::Error> {
        let row = Self {
            template: wire.template,
            adapter_id: wire.adapter,
            pick: match wire.pick {
                PickWire::Base => TemplateAdapterPick::Base,
                PickWire::Measured => TemplateAdapterPick::Measured,
                PickWire::Assigned { cause } => TemplateAdapterPick::Assigned(cause),
            },
        };
        if let Some(text) = template_adapter_row_shape_refusal(&row) {
            return Err(text);
        }
        Ok(row)
    }
}
