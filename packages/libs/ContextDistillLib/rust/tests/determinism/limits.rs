// codechi:test rit
//! The caller-supplied reference-expansion limits: passed to the reducer and the
//! distiller, and read from product settings.

use super::support::visible_source;

use context_distill_lib::complete_content::{CompleteContentReducer, ReferenceExpansionLimits};
use context_distill_lib::converter::ContextDistillConverter;
use context_distill_lib::distiller::ContextDistiller;
use context_distill_lib::input::DistillationInput;
use moot_product_identity::settings::ProductSettings;

/// The same source and the same caller-supplied limits give the same reducer result.
#[test]
fn reducer_with_supplied_limits_is_deterministic() {
    // The source is the one the existing unicode clock test in
    // complete_content_conformance.rs asserts compacts ("1 The spoken phrase.").
    let source = format!(
        "## Transcript\n{}",
        "[٠٠:٠١] The spoken phrase.\n".repeat(80)
    );
    let limits = ReferenceExpansionLimits::new(8_388_608, 64);
    let first = CompleteContentReducer::distill(&source, limits, |s| s.len() as u64).unwrap();
    let second = CompleteContentReducer::distill(&source, limits, |s| s.len() as u64).unwrap();
    assert_ne!(
        first.text, source,
        "the source must compact for this test to mean anything"
    );
    assert_eq!(first, second);
}

/// The limits the caller supplies decide whether an expansion is refused, and the
/// refusal reports the supplied values, not defaults.
#[test]
fn reducer_tight_limit_yields_reference_expansion_error() {
    let source = visible_source(200, 20);

    // Generous limits: the 4,221-byte expansion is accepted, so no error and the
    // visible form is in use.
    let generous = ReferenceExpansionLimits::new(8_388_608, 64);
    let accepted = CompleteContentReducer::distill(&source, generous, |s| s.len() as u64).unwrap();
    assert_eq!(accepted.reference_expansion_error, None);
    assert!(
        accepted.visible_refs,
        "the expansion must run and be accepted under generous limits"
    );

    // Tight byte limit: the 201-byte first expansion exceeds 100 bytes.
    let tight = ReferenceExpansionLimits::new(100, 3);
    let refused = CompleteContentReducer::distill(&source, tight, |s| s.len() as u64).unwrap();
    let error = refused
        .reference_expansion_error
        .expect("a 201-byte expansion must trip a 100-byte limit");
    assert_eq!(error.code, "reference_expansion_limit_exceeded");
    assert_eq!(error.message, "Reference expansion limit exceeded");
    assert_eq!(error.max_bytes, 100);
    assert_eq!(error.max_ratio, 3);
    assert!(error.attempted_bytes > error.max_bytes);
    assert_eq!(refused.text, source);
    assert!(!refused.visible_refs);

    // The ratio is supplied too: a 1x ratio trips on this source while max_bytes stays
    // at the generous value.
    let ratio_only = ReferenceExpansionLimits::new(8_388_608, 1);
    let ratio_error = CompleteContentReducer::distill(&source, ratio_only, |s| s.len() as u64)
        .unwrap()
        .reference_expansion_error
        .expect("a 1x ratio must trip on a 4,221-byte expansion of an 872-byte source");
    assert_eq!((ratio_error.max_bytes, ratio_error.max_ratio), (8_388_608, 1));
}

/// A distiller passes the limits it was built with into the complete-form reducer.
#[test]
fn complete_dispatch_uses_the_distillers_limits() {
    // Twenty identical long lines (131 characters plus a newline, over the reducer's
    // 100-character floor). repeat() turns them into one DEFINE and 19 REPEAT
    // references. The 132-byte DEFINE value is refused under a 64-byte limit and
    // accepted under the generous one.
    let source = "Nora may arrive on Tuesday, unless the train is cancelled, so the quarterly budget review moves to the following committee meeting.\n"
        .repeat(20);
    let input = DistillationInput::new(&source, "");
    let tight = ContextDistiller::new(ReferenceExpansionLimits::new(64, 64))
        .distill(&input, ContextDistillConverter::CompleteFormV6);
    let generous = ContextDistiller::new(ReferenceExpansionLimits::new(8_388_608, 64))
        .distill(&input, ContextDistillConverter::CompleteFormV6);
    assert_eq!(tight.compact_core, source);
    assert_ne!(generous.compact_core, source);
    assert!(generous.compact_core.len() < source.len());
}

/// A settings value maps to the limits field for field: defaults give the published
/// 8 MiB and 64x, and an edited value comes through unchanged.
#[test]
fn limits_from_settings_carry_the_settings_fields() {
    let defaults = ProductSettings::default();
    assert_eq!(
        ReferenceExpansionLimits::from_settings(&defaults),
        ReferenceExpansionLimits::new(8_388_608, 64)
    );

    let modified = ProductSettings {
        context_distill_reference_expansion_max_bytes: 4_096,
        context_distill_reference_expansion_max_ratio: 7,
        ..ProductSettings::default()
    };
    let limits = ReferenceExpansionLimits::from_settings(&modified);
    assert_eq!(limits, ReferenceExpansionLimits::new(4_096, 7));
    assert_eq!((limits.max_bytes, limits.max_ratio), (4_096, 7));
}
