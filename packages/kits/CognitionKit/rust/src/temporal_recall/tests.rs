// codechi:test rit
use super::*;
use std::collections::HashMap;

use genius_locus_kit::EstateCoordinator;
use locus_kit::filter::Filter;

use crate::error::RecipeRunError;

use super::explicit_bound::explicit_bound;

#[test]
fn epoch_ms_to_iso_pins() {
    assert_eq!(epoch_ms_to_iso(1_689_604_260_000), "2023-07-17T14:31:00Z");
    assert_eq!(epoch_ms_to_iso(0), "1970-01-01T00:00:00Z");
}

#[test]
fn iso_to_epoch_ms_roundtrip() {
    assert_eq!(iso_to_epoch_ms("2023-07-17T14:31:00Z"), Some(1_689_604_260_000));
    assert_eq!(iso_to_epoch_ms("1970-01-01T00:00:00Z"), Some(0));
    for pin in ["2023-05-08T00:00:00Z", "2024-02-29T23:59:59Z", "2026-08-19T19:01:42Z"] {
        assert_eq!(epoch_ms_to_iso(iso_to_epoch_ms(pin).unwrap()), pin);
    }
    assert_eq!(iso_to_epoch_ms("May 2023"), None);
}

#[test]
fn explicit_bounds() {
    assert_eq!(explicit_bound("2023-05-08", true).unwrap(), "2023-05-08T00:00:00Z");
    assert_eq!(explicit_bound("2023-05-08", false).unwrap(), "2023-05-08T23:59:59Z");
    assert!(explicit_bound("May 2023", true).is_err());
}

#[test]
fn grab_and_mode_parse() {
    assert_eq!(TemporalGrab::parse(None).unwrap(), TemporalGrab::Pool);
    assert_eq!(TemporalGrab::parse(Some("dated")).unwrap(), TemporalGrab::Dated);
    assert!(TemporalGrab::parse(Some("union")).is_err());
    assert_eq!(TemporalWindowMode::parse(Some("tight")).unwrap(), TemporalWindowMode::Tight);
}

/// Non-digit bytes in digit positions must be rejected, never accepted into the
/// window. A 20-byte value with a multibyte character must not reach a fixed slice.
#[test]
fn explicit_bound_rejects_non_digit_shapes() {
    assert!(explicit_bound("2023-aa-bb", true).is_err());
    assert!(explicit_bound("2023-01-0é", true).is_err());
    // 20 bytes ending in Z with an embedded multibyte character.
    assert!(explicit_bound("123456789é12345678Z", true).is_err());
    assert!(explicit_bound("9999-99-99T99:99:9Z", true).is_err());
}

/// Tight mode with no resolvable window is caller misuse (SPEC § 4.12): an
/// empty estate gives the month-only parse no year, and the query states no
/// date. The detail is Swift's `TemporalRecallError` description byte for
/// byte. Twin of Swift `tightModeWithoutWindowIsRefused`.
#[test]
fn tight_mode_without_window_is_refused() {
    use locus_kit::drawer_store::DrawerStore;
    use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
    use locus_kit::estate_types::OwnerCredentials;
    use std::sync::Arc;

    const NOW: i64 = 1_700_000_000_000;
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord.open(store, OwnerCredentials::new("owner"), 0, 100).unwrap();

    let result = run(
        &coord, &handle, "what did we settle on the budget", Filter::CurrentlyBelieve, 5,
        TEMPORAL_DEFAULT_POOL, TemporalWindowMode::Tight, TemporalGrab::Pool, None, None,
        NOW, &HashMap::new(),
    );
    match result {
        Err(RecipeRunError::Substrate(e)) => {
            assert_eq!(e.operation, "temporal_recall");
            assert_eq!(
                e.detail,
                "temporal_recall: window \"tight\" requires a date — none was parsed from the \
                 query and no from/to was supplied"
            );
        }
        other => panic!("expected the temporal_recall refusal, got {other:?}"),
    }
}

#[test]
fn explicit_bound_accepts_strict_shapes() {
    assert_eq!(
        explicit_bound("2023-04-01", true).unwrap(),
        "2023-04-01T00:00:00Z");
    assert_eq!(
        explicit_bound("2023-04-01T12:30:00Z", false).unwrap(),
        "2023-04-01T12:30:00Z");
}
