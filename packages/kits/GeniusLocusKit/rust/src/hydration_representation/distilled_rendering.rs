//! The inline distilled rendering of one item's content.

use context_distill_lib::complete_content::ReferenceExpansionLimits;

/// The inline distilled rendering of one item's content: the converter
/// (`crate::DISTILLATION_CONVERTER`) receives the complete verbatim text and
/// compacts eligible forms without selecting away passages. Pure — no I/O or
/// clock. Runs at read time instead of changing stored content. `limits` are
/// the caller's reference-expansion limits; a limit too small for the
/// expansion makes the distiller fall back to the source text unchanged.
pub fn distilled_rendering(content: &str, limits: ReferenceExpansionLimits) -> String {
    use context_distill_lib::distiller::ContextDistiller;
    use context_distill_lib::input::DistillationInput;

    ContextDistiller::new(limits)
        .distill(&DistillationInput::new(content, ""), crate::DISTILLATION_CONVERTER)
        .ai_text
}
