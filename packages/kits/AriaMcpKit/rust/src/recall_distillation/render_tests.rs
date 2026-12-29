// codechi:test rit
//! Tests for `recall_distillation::render`.

use context_distill_lib::{
    complete_content::ReferenceExpansionLimits,
    distiller::ContextDistiller,
    input::DistillationInput,
};
use moot_product_identity::settings::ProductSettings;

use super::{render, CONVERTER};

#[test]
fn whole_document_matches_original_recipe_above_old_byte_cap() {
    let source = format!("# Notes\n\n```text\n{}\n```\n\nKeep this qualification.\n", "entry ".repeat(6000));
    assert!(source.len() > 32768);
    let limits = ReferenceExpansionLimits::from_settings(&ProductSettings::default());
    let expected = ContextDistiller::new(limits).distill(&DistillationInput::new(&source, ""), CONVERTER);
    assert_eq!(render(&source, limits), expected.ai_text);
}
#[test]
fn fragmented_input_returns_exact_original() {
    let source = format!("\n  {}\n  ", (0..1501).map(|i| format!("- Item {i}.")).collect::<Vec<_>>().join("\n"));
    let limits = ReferenceExpansionLimits::from_settings(&ProductSettings::default());
    assert_eq!(render(&source, limits), source);
}

#[test]
fn intent_span_render_ignores_reference_expansion_limits() {
    let limits = ReferenceExpansionLimits::from_settings(&ProductSettings::default());
    let sources = [
        format!("# Notes\n\n```text\n{}\n```\n\nKeep this qualification.\n", "entry ".repeat(6000)),
        format!("\n  {}\n  ", (0..1501).map(|i| format!("- Item {i}.")).collect::<Vec<_>>().join("\n")),
    ];
    for source in sources {
        assert_eq!(render(&source, ReferenceExpansionLimits::new(1, 1)), render(&source, limits));
    }
}
