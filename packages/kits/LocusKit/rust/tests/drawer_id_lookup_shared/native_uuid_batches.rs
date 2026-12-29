// codechi:test zit
//! Batches on a native UUID store keep the physical copies and their priority.

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer::Drawer;
use locus_kit::filter::HydrationLevel;

use super::support::{VECTOR_LOWER, VECTOR_UPPER, tid, strings, sorted, Checks, UPPER_BODY, LOWER_BODY, UPPER_UDC, LOWER_UDC, native_pair};

/// The bodies of the drawers in `drawers`, sorted.
fn sorted_contents(drawers: &[Drawer]) -> Vec<String> {
    let mut contents: Vec<String> = drawers.iter().map(|d| d.content.clone()).collect();
    contents.sort();
    contents
}

/// The copy a hydrated drawer is, read from the field its level returns: the body at Full, the UDC subject
/// code at Structured, and the sensitivity tier at BitmapOnly.
fn copy_marker(level: HydrationLevel, drawer: &Drawer) -> String {
    match level {
        HydrationLevel::Full => drawer.content.clone(),
        HydrationLevel::Structured => drawer.udc_code.clone(),
        HydrationLevel::BitmapOnly => format!("tier{}", (drawer.adjective_bitmap >> 6) & 0x3f),
    }
}

/// The marker `copy_marker` reads from the uppercase copy (`upper`) or the lowercase copy at `level`.
fn expected_marker(level: HydrationLevel, upper: bool) -> String {
    match (level, upper) {
        (HydrationLevel::Full, true) => UPPER_BODY.to_string(),
        (HydrationLevel::Full, false) => LOWER_BODY.to_string(),
        (HydrationLevel::Structured, true) => UPPER_UDC.to_string(),
        (HydrationLevel::Structured, false) => LOWER_UDC.to_string(),
        (HydrationLevel::BitmapOnly, true) => format!("tier{}", AdjectiveSensitivity::Restricted.raw_value()),
        (HydrationLevel::BitmapOnly, false) => format!("tier{}", AdjectiveSensitivity::Normal.raw_value()),
    }
}

// MARK: - 18. Native batches, hydration and the Estate's collision fallback

/// The store's batch read returns each physical copy once, however often a caller repeats a spelling: the
/// native-UUID copy and the lowercase TEXT copy both come back, in either insert order.
#[test]
fn native_uuid_store_batches_preserve_physical_copies() {
    let mut checks = Checks::default();
    let both = sorted(&[UPPER_BODY, LOWER_BODY]);
    for upper_first in [true, false] {
        let h = native_pair(upper_first);
        let mixed = h.store.get_drawers(&[VECTOR_UPPER, VECTOR_LOWER, VECTOR_UPPER]);
        checks.check(mixed.is_ok(), format!("upper first {upper_first}: the mixed batch reads without error"));
        let mixed = mixed.unwrap_or_default();
        checks.check(mixed.len() == 2 && sorted_contents(&mixed) == both,
                     format!("upper first {upper_first}: the mixed batch returns each physical copy once, got {} rows", mixed.len()));

        let repeated = h.store.get_drawers(&[VECTOR_UPPER, VECTOR_UPPER, VECTOR_UPPER]);
        checks.check(repeated.is_ok(), format!("upper first {upper_first}: the repeated batch reads without error"));
        let repeated = repeated.unwrap_or_default();
        checks.check(repeated.len() == 2 && sorted_contents(&repeated) == both,
                     format!("upper first {upper_first}: repeated upper ids return both copies once, got {} rows", repeated.len()));
    }
    checks.finish("native_uuid_store_batches_preserve_physical_copies");
}

/// Each hydration level returns both physical copies, once each, in the order the request prefers: the copy
/// matching the first requested spelling leads, and within that spelling the exact copy comes first. At
/// Structured and BitmapOnly the body is never read, so each copy is identified by its subject code or tier.
#[test]
fn native_uuid_hydrated_batches_preserve_physical_priority() {
    let mut checks = Checks::default();
    for upper_first in [true, false] {
        for level in [HydrationLevel::Full, HydrationLevel::Structured, HydrationLevel::BitmapOnly] {
            let h = native_pair(upper_first);
            let requests = [
                ("upper-first", [VECTOR_UPPER, VECTOR_LOWER], [true, false]),
                ("lower-first", [VECTOR_LOWER, VECTOR_UPPER], [false, true]),
            ];
            for (preference, request, copies) in requests {
                let name = format!("insert upper first {upper_first}, {level:?}, {preference} request");
                let got = h.store.get_drawers_at(&strings(&request), level);
                checks.check(got.is_ok(), format!("{name}: the batch reads without error"));
                let got = got.unwrap_or_default();
                let markers: Vec<String> = got.iter().map(|d| copy_marker(level, d)).collect();
                let want: Vec<String> = copies.iter().map(|upper| expected_marker(level, *upper)).collect();
                checks.check(markers == want, format!("{name}: markers {markers:?}, want {want:?}"));
                if level != HydrationLevel::Full {
                    checks.check(got.iter().all(|d| d.content.is_empty()), format!("{name}: the body is not read"));
                }
            }
        }
    }
    checks.finish("native_uuid_hydrated_batches_preserve_physical_priority");
}

/// The Estate's batch read returns, for each request in order, the copy that request selects: a repeated
/// caller id repeats its copy and an absent id is omitted. The native-UUID copy and the lowercase TEXT copy
/// stay distinct even though they decode to one id.
#[test]
fn native_uuid_estate_batch_preserves_priority() {
    let mut checks = Checks::default();
    let missing = tid("absent-drawer");
    for upper_first in [true, false] {
        let h = native_pair(upper_first);
        let mixed = h.estate.get_drawers(&[VECTOR_UPPER, VECTOR_LOWER, VECTOR_UPPER, missing.as_str()]);
        checks.check(mixed.is_ok(), format!("upper first {upper_first}: the Estate batch reads without error"));
        let contents: Vec<String> = mixed.unwrap_or_default().into_iter().map(|d| d.content).collect();
        checks.check(contents == strings(&[UPPER_BODY, LOWER_BODY, UPPER_BODY]),
                     format!("upper first {upper_first}: caller order, repeats and omission, got {contents:?}"));

        let reversed = h.estate.get_drawers(&[VECTOR_LOWER, VECTOR_UPPER]);
        checks.check(reversed.is_ok(), format!("upper first {upper_first}: the reversed Estate batch reads without error"));
        let contents: Vec<String> = reversed.unwrap_or_default().into_iter().map(|d| d.content).collect();
        checks.check(contents == strings(&[LOWER_BODY, UPPER_BODY]),
                     format!("upper first {upper_first}: the reversed request keeps its order, got {contents:?}"));
    }
    checks.finish("native_uuid_estate_batch_preserves_priority");
}
