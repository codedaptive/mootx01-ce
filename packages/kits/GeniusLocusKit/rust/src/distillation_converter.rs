// distillation_converter.rs: the product's one choice of read-time distillation converter.

/// The product's active read-time converter: complete-form v6.
/// Compacts the complete source rather than selecting passages. Every distilled rendering is
/// computed inline at read time from the verbatim content
/// (`hydration_representation::distilled_rendering`); nothing stores it.
/// Readers below GLK (CognitionKit, the CLI) take the converter from here,
/// never from the library directly, so the choice of converter lives in
/// exactly one place. The v23.2 ruleset stays in the library; nothing here
/// routes between converters.
pub const DISTILLATION_CONVERTER: context_distill_lib::converter::ContextDistillConverter =
    context_distill_lib::converter::ContextDistillConverter::CompleteFormV6;
