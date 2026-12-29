//! `render`: one memory-get distilled read through `CONVERTER`.

use context_distill_lib::{
    complete_content::ReferenceExpansionLimits,
    distiller::ContextDistiller,
    input::DistillationInput,
};

use super::CONVERTER;

pub(crate) fn render(original: &str, limits: ReferenceExpansionLimits) -> String {
    // The intent-span path does not read expansion limits; the distiller's
    // constructor requires them for its complete-form converter.
    let result = ContextDistiller::new(limits).distill_with_selection_budget(
        &DistillationInput::new(original, ""), CONVERTER, true);
    if result.selection_details["compression_skipped"].as_bool() == Some(true) {
        original.to_owned()
    } else { result.ai_text }
}
