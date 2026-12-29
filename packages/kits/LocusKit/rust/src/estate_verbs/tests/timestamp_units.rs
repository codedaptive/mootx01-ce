// codechi:test zit
use super::support::*;

// --- Timestamp-unit guards ---
//
// The whole boundary is epoch MILLISECONDS: `HLCGenerator::send` stores
// `now` directly as `last_physical`, and `TypedValue::Timestamp` is a
// millisecond codec. Nothing multiplies on the way in. A verb that supplies
// seconds backdates its event to 1970 and breaks HLC audit ordering.

#[test]
fn mutate_confirm_hlc_physical_time_is_millisecond_magnitude() {
    // HLCGenerator::send only adopts `now` when `now > last_physical`; otherwise
    // it bumps the logical counter and inherits the previous physical time. If a
    // capture in this same process has already pushed `last_physical` to ~1.7e12,
    // a seconds-valued mutation inherits the correct magnitude and the defect is
    // invisible. So the test captures at an early-1970 instant, which matches a
    // daemon restart: a generator whose `last_physical` is not yet at millisecond
    // magnitude. The mutation then stamps the fixed millisecond instant
    // `MUTATE_NOW` passed to `mutate_at` (no wall clock); a seconds-valued
    // instant (~1.7e9) would exceed the capture's, be adopted as the physical
    // time, and fail this assert.
    let estate = make_estate();
    let frame = CaptureFrame::new(
        "hlc-magnitude check",
        CaptureChannel::Typed,
        "study",
        LatticeAnchor::udc("5"),
        "alice",
        "test-v1",
    );
    // 1970-01-12 in epoch ms — a valid instant well below both the
    // seconds-magnitude (~1.7e9) and millisecond-magnitude (~1.7e12) values.
    const EARLY_MS: i64 = 1_000_000;
    let drawer = estate.capture(frame, EARLY_MS).unwrap();

    estate
        .mutate_at(&drawer.id, MutationKind::Confirm, None, MUTATE_NOW)
        .unwrap();

    // Two audit events: capture (index 0) and confirm (index 1).
    let events = estate
        .store
        .audit_events_for_row(&drawer.id)
        .expect("InMemoryDrawerStore must return audit events");
    assert_eq!(events.len(), 2, "expected capture + confirm audit events");

    let hlc = events[1].hlc;
    assert!(
        hlc.physical_time >= 1_672_531_200_000 && hlc.physical_time < 2_051_222_400_000,
        "confirm audit HLC physical_time must be epoch milliseconds (~1.7e12, got {}); \
         a ~1.7e9 value means the mutation instant reached the HLC as seconds",
        hlc.physical_time
    );

    // Ordering: the mutation must sort AFTER the capture it modified.
    // A seconds-valued timestamp would break this ordering in the audit log.
    assert!(
        events[1].hlc.physical_time > events[0].hlc.physical_time,
        "mutation (physical {}) must sort after the capture it modified (physical {})",
        events[1].hlc.physical_time,
        events[0].hlc.physical_time
    );
}
