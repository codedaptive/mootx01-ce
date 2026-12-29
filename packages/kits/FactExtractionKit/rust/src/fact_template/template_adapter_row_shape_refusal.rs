use super::{TemplateAdapterPick, TemplateAdapterRow};

pub(crate) fn template_adapter_row_shape_refusal(row: &TemplateAdapterRow) -> Option<String> {
    match (&row.pick, &row.adapter_id) {
        (TemplateAdapterPick::Base, Some(id)) => Some(format!(
            "template adapter table row {} picks base but names adapter {id}",
            row.template
        )),
        (TemplateAdapterPick::Base, None) | (_, Some(_)) => None,
        (_, None) => Some(format!("template adapter table row {} names no adapter", row.template)),
    }
}
