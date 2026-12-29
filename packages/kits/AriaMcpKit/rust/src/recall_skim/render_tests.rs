// codechi:test rit
//! Tests for `recall_skim::render`: completeness, source order, oversized groups and the expansion limits.

use context_distill_lib::{complete_content::ReferenceExpansionLimits, passage_views};
use moot_product_identity::settings::ProductSettings;

use super::render;

/// The product-default bounds (8_388_608 bytes, ratio 64). The existing
/// assertions in this module were written under these limits.
fn explicit_test_limits() -> ReferenceExpansionLimits {
    ReferenceExpansionLimits::from_settings(&ProductSettings::default())
}

/// Generous bounds: the repeated-line expansion fits, so GLK emits [[TSREF:...]] markers.
fn generous_limits() -> ReferenceExpansionLimits {
    ReferenceExpansionLimits::new(8_388_608, 64)
}

/// Byte-restrictive bounds: the 1-byte cap refuses the expansion, so GLK returns the source.
fn byte_restrictive_limits() -> ReferenceExpansionLimits {
    ReferenceExpansionLimits::new(1, 64)
}

/// Ratio-restrictive bounds: the ratio cap of 1 refuses the expansion, so GLK returns the source.
fn ratio_restrictive_limits() -> ReferenceExpansionLimits {
    ReferenceExpansionLimits::new(8_388_608, 1)
}

/// A heading, then one long line repeated 30 times, then a closing sentence. The
/// repeats are what GLK expands into [[TSREF:...]] references, and only that
/// expansion is bounded by the supplied limits.
fn repeated_review_source() -> String {
    const LINE: &str = "The quarterly review covered the reactor schedule, the uptime figures, and the staffing plan in detail for the whole group.\n";
    format!("## Review\n{}Review complete.", LINE.repeat(30))
}

#[test]
fn skim_short_empty_and_unicode_are_complete() {
    for text in ["", "Café 東京 🌱 is open."] {
        let skim = render(text, explicit_test_limits());
        assert_eq!(skim.text, text);
        assert!(skim.complete && skim.budget_honored);
        assert!(skim.savings.starts_with("🌱"));
    }
}

#[test]
fn skim_keeps_source_order_and_omits_tail_from_wire() {
    let first = "Opening fact about the conference. ".repeat(8);
    let source = format!("{first}\n\nThe omitted tail has another fact. {}", "detail ".repeat(70));
    let skim = render(&source, explicit_test_limits());
    assert!(skim.text.starts_with("Opening fact"));
    assert!(!skim.text.contains("omitted tail"));
    assert!(!skim.complete && skim.budget_honored);
    let wire = serde_json::to_value(&skim).unwrap();
    assert_eq!(wire.as_object().unwrap().len(), 4);
    assert!(wire.get("continuation").is_none());
    assert!(wire.get("fullText").is_none());
    assert!(!wire.to_string().contains("omitted tail"));
}

#[test]
fn skim_reports_oversized_intact_group() {
    let source = "東京".repeat(100);
    let skim = render(&source, explicit_test_limits());
    assert_eq!(skim.text, source);
    assert!(skim.complete);
    assert!(!skim.budget_honored);
}

#[test]
fn skim_honours_supplied_reference_expansion_limits() {
    let source = repeated_review_source();
    let reduced = genius_locus_kit::hydration_representation::distilled_rendering(&source, generous_limits());
    assert!(reduced.contains("[[TSREF:"), "generous bounds must expand the repeats: {reduced}");
    for limits in [byte_restrictive_limits(), ratio_restrictive_limits()] {
        assert_eq!(
            genius_locus_kit::hydration_representation::distilled_rendering(&source, limits),
            source,
        );
    }

    // Generous: the preview is PassageViews' source-order view at budget 512 of the
    // expanded text, and the savings line is computed from that preview.
    let view = passage_views::skim(&reduced, "", 512, false).expect("fixed positive skim budget");
    let generous = render(&source, generous_limits());
    assert_eq!(generous.text, view.text);
    assert_eq!(generous.complete, view.complete);
    assert_eq!(generous.budget_honored, view.budget_honored);
    assert_eq!(
        generous.savings,
        cognition_kit::distilled_savings_text(&source, &reduced, true, Some(view.text.as_str())),
    );
    assert_ne!(generous.text, source);

    // Restrictive: the source is one intact group over the budget, so it is returned
    // whole with complete=true and budget_honored=false.
    for limits in [byte_restrictive_limits(), ratio_restrictive_limits()] {
        let restrictive = render(&source, limits);
        assert_eq!(restrictive.text, source);
        assert!(restrictive.complete);
        assert!(!restrictive.budget_honored);
        assert_eq!(
            restrictive.savings,
            cognition_kit::distilled_savings_text(&source, &source, true, Some(source.as_str())),
        );
    }
}
