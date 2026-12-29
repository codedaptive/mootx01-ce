// codechi:test rit
//! Tests of the hydration representation selector and the distilled rendering.

use super::*;
use context_distill_lib::complete_content::ReferenceExpansionLimits;
use locus_kit::drawer::Drawer;

fn drawer(content: &str) -> Drawer {
    Drawer::new("d1", content, "parent", "tester", 0, "m1")
}

/// Generous limits: the expansion fits, so the distiller compacts.
fn generous() -> ReferenceExpansionLimits {
    ReferenceExpansionLimits::new(8_388_608, 64)
}

/// Tiny limits: the expansion is refused, so the distiller falls back to the source.
fn tiny() -> ReferenceExpansionLimits {
    ReferenceExpansionLimits::new(1, 1)
}

/// Transcript source that ContextDistillLib compacts under generous limits
/// (the same source as ContextDistillLib rust/tests/determinism.rs `reducer_with_supplied_limits_is_deterministic`).
/// Its timestamp rewrite is not limit-gated, so it does NOT refuse under tiny
/// limits; it is the TV1 vector only.
fn transcript() -> String {
    let mut s = String::from("## Transcript\n");
    for _ in 0..80 {
        s.push_str("[\u{0660}\u{0660}:\u{0660}\u{0661}] The spoken phrase.\n");
    }
    s
}

/// Repeated-line source for the refusal vector. Lines of 100+ characters that
/// repeat become REPEAT references, and only that expansion is bounded by the
/// limits: under tiny limits the reducer refuses and the output is the source.
fn repeated_review() -> String {
    let line = "The quarterly review covered the reactor schedule, the uptime figures, \
                and the staffing plan in detail for the whole group.\n";
    let mut s = String::from("## Review\n");
    for _ in 0..30 {
        s.push_str(line);
    }
    s
}

#[test]
fn content_variants_read_the_column() {
    let d = drawer("The original body.");
    assert_eq!(
        resolve_hydration_representation(HydrationRepresentation::Content, &d, generous()),
        "The original body."
    );
    assert_eq!(
        resolve_hydration_representation(
            HydrationRepresentation::ContentTokenized,
            &d,
            generous()
        ),
        "Original body."
    );
}

#[test]
fn distilled_variants_render_inline_from_content() {
    let body = "The reactor schedule moved to March. Sarah approved the reactor plan. \
                The reactor uptime is twelve percent better.";
    let d = drawer(body);
    let rendered =
        resolve_hydration_representation(HydrationRepresentation::Distilled, &d, generous());
    assert_eq!(
        rendered,
        distilled_rendering(body, generous()),
        "the selector is the inline converter"
    );
    assert!(!rendered.is_empty());
    assert_eq!(
        resolve_hydration_representation(
            HydrationRepresentation::DistilledTokenized,
            &d,
            generous()
        ),
        substrate_ml::token_compaction::compact(&rendered)
    );
    assert!(estimated_token_count(&rendered) > 0);
}

#[test]
fn generous_limits_compact_the_transcript() {
    let source = transcript();
    assert_ne!(distilled_rendering(&source, generous()), source);
}

#[test]
fn generous_limits_compact_the_repeated_review() {
    let source = repeated_review();
    assert_ne!(distilled_rendering(&source, generous()), source);
}

#[test]
fn tiny_limits_refuse_the_expansion_and_return_the_source() {
    let source = repeated_review();
    assert_eq!(distilled_rendering(&source, tiny()), source);
}

#[test]
fn selector_honours_the_callers_limits() {
    let source = repeated_review();
    let d = drawer(&source);
    assert_eq!(
        resolve_hydration_representation(HydrationRepresentation::Distilled, &d, tiny()),
        source
    );
    assert_eq!(
        resolve_hydration_representation(HydrationRepresentation::Distilled, &d, generous()),
        distilled_rendering(&source, generous())
    );
    assert_eq!(
        resolve_hydration_representation(
            HydrationRepresentation::DistilledTokenized,
            &d,
            generous()
        ),
        substrate_ml::token_compaction::compact(&distilled_rendering(&source, generous()))
    );
}

#[test]
fn wire_spellings_round_trip() {
    for (name, sel) in [
        ("content", HydrationRepresentation::Content),
        ("distilled", HydrationRepresentation::Distilled),
        ("content_tokenized", HydrationRepresentation::ContentTokenized),
        ("distilled_tokenized", HydrationRepresentation::DistilledTokenized),
    ] {
        assert_eq!(HydrationRepresentation::from_wire(name), Some(sel));
    }
    assert_eq!(HydrationRepresentation::from_wire("bogus"), None);
}
