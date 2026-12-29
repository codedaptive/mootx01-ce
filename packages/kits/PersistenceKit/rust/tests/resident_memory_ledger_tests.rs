// codechi:test zit
//! ResidentMemoryLedger: the one process-wide ledger with one shared cap for
//! resident index memory (PERSISTENCEKIT_SPEC I-22a). The literals asserted here
//! must match the Swift port's for the same inputs.
//!
//! Every test builds its own ledger. Only `shared_defaults_to_quarter_of_ram`
//! reads `ResidentMemoryLedger::shared()`, and it never configures or charges
//! it, because the shared ledger is process-global and cargo runs tests on
//! parallel threads.

use std::sync::Arc;

use persistence_kit::{physical_memory_bytes, ResidentIndexBudget, ResidentMemoryLedger};

/// 8 GiB, the same literal the ResidentIndexBudget tests use.
const EIGHT_GIB: u64 = 8_589_934_592;

fn bytes_ledger(cap: u64) -> ResidentMemoryLedger {
    ResidentMemoryLedger::new(ResidentIndexBudget::Bytes(cap), Some(EIGHT_GIB))
}

#[test]
fn ceiling_from_system_fraction() {
    let ledger = ResidentMemoryLedger::new(ResidentIndexBudget::SystemFraction(0.25), Some(EIGHT_GIB));
    assert_eq!(ledger.ceiling_bytes(), Some(2_147_483_648));
    assert_eq!(ledger.reserved_bytes(), 0);
    assert_eq!(ledger.refusal_count(), 0);
}

#[test]
fn no_cap_admits_everything() {
    let unbounded = ResidentMemoryLedger::new(ResidentIndexBudget::Unbounded, Some(EIGHT_GIB));
    let undetectable = ResidentMemoryLedger::new(ResidentIndexBudget::SystemFraction(0.25), None);
    let zero_ram = ResidentMemoryLedger::new(ResidentIndexBudget::SystemFraction(0.25), Some(0));
    for ledger in [unbounded, undetectable, zero_ram] {
        assert_eq!(ledger.ceiling_bytes(), None);
        assert!(ledger.reserve("a", "m", u64::MAX));
        assert!(ledger.reserve("b", "m", u64::MAX));
        // Saturates instead of wrapping on overflow.
        assert_eq!(ledger.reserved_bytes(), u64::MAX);
        assert_eq!(ledger.refusal_count(), 0);
    }
}

#[test]
fn shared_defaults_to_quarter_of_ram() {
    let expected = ResidentIndexBudget::SystemFraction(0.25).ceiling_bytes(physical_memory_bytes());
    assert_eq!(ResidentMemoryLedger::shared().ceiling_bytes(), expected);
    assert!(std::ptr::eq(ResidentMemoryLedger::shared(), ResidentMemoryLedger::shared()));
}

#[test]
fn refuses_past_the_cap() {
    let ledger = bytes_ledger(1_000);
    assert!(ledger.reserve("estate-a", "model-1", 600));
    // Exactly at the cap is admitted: refusal is reserved + bytes > cap.
    assert!(ledger.reserve("estate-a", "model-2", 400));
    assert_eq!(ledger.reserved_bytes(), 1_000);
    assert!(!ledger.reserve("estate-a", "model-3", 1));
    assert_eq!(ledger.reserved_bytes(), 1_000);
    assert_eq!(ledger.refusal_count(), 1);
    // A zero-byte reserve never exceeds the cap.
    assert!(ledger.reserve("estate-a", "model-4", 0));
}

#[test]
fn owners_share_one_cap() {
    let ledger = bytes_ledger(1_000);
    assert!(ledger.reserve("estate-a", "model", 700));
    assert!(!ledger.reserve("estate-b", "model", 400));
    assert!(ledger.reserve("estate-b", "model", 300));
    assert_eq!(ledger.reserved_bytes_for("estate-a"), 700);
    assert_eq!(ledger.reserved_bytes_for("estate-b"), 300);
    assert_eq!(ledger.reserved_bytes(), 1_000);
    assert_eq!(ledger.refusal_count(), 1);
}

#[test]
fn re_reserve_replaces() {
    let ledger = bytes_ledger(1_000);
    assert!(ledger.reserve("a", "k", 600));
    // 900 replaces 600; the projected total is 900, not 1_500.
    assert!(ledger.reserve("a", "k", 900));
    assert_eq!(ledger.reserved_bytes(), 900);
    assert!(!ledger.reserve("a", "k", 1_100));
    assert_eq!(ledger.reserved_bytes(), 900);
    assert_eq!(ledger.reserved_bytes_for("a"), 900);
    assert_eq!(ledger.refusal_count(), 1);
}

#[test]
fn release_credits() {
    let ledger = bytes_ledger(1_000);
    assert!(ledger.reserve("a", "k1", 300));
    assert!(ledger.reserve("a", "k2", 200));
    assert!(ledger.reserve("b", "k1", 400));
    ledger.release("a", "k1");
    assert_eq!(ledger.reserved_bytes(), 600);
    // Releasing an unknown key, or the same key twice, is a no-op.
    ledger.release("a", "k1");
    ledger.release("zz", "k1");
    assert_eq!(ledger.reserved_bytes(), 600);
    ledger.release_all("a");
    assert_eq!(ledger.reserved_bytes_for("a"), 0);
    assert_eq!(ledger.reserved_bytes_for("b"), 400);
    assert_eq!(ledger.reserved_bytes(), 400);
    // The freed bytes are available to another owner.
    assert!(ledger.reserve("c", "k", 600));
}

#[test]
fn configure_lowers_cap() {
    let ledger = bytes_ledger(1_000);
    assert!(ledger.reserve("a", "k", 800));
    ledger.configure(ResidentIndexBudget::Bytes(500), Some(EIGHT_GIB));
    assert_eq!(ledger.ceiling_bytes(), Some(500));
    assert_eq!(ledger.reserved_bytes(), 800);
    assert!(!ledger.reserve("b", "k", 1));
    ledger.release("a", "k");
    assert!(ledger.reserve("b", "k", 500));
    ledger.configure(ResidentIndexBudget::SystemFraction(0.25), Some(EIGHT_GIB));
    assert_eq!(ledger.ceiling_bytes(), Some(2_147_483_648));
}

#[test]
fn zero_byte_refused_over_lowered_cap() {
    let ledger = bytes_ledger(1_000);
    assert!(ledger.reserve("a", "k", 800));
    ledger.configure(ResidentIndexBudget::Bytes(500), Some(EIGHT_GIB));
    assert!(!ledger.reserve("b", "k", 0));
    assert_eq!(ledger.refusal_count(), 1);
}

#[test]
fn overflow_is_refused() {
    let ledger = bytes_ledger(u64::MAX);
    assert!(ledger.reserve("a", "k", u64::MAX));
    assert!(!ledger.reserve("b", "k", 1));
    assert_eq!(ledger.reserved_bytes(), u64::MAX);
    assert_eq!(ledger.refusal_count(), 1);
}

#[test]
fn overflowing_others_refuse_zero_bytes() {
    let ledger = ResidentMemoryLedger::new(ResidentIndexBudget::Unbounded, Some(EIGHT_GIB));
    assert!(ledger.reserve("a", "k", u64::MAX));
    assert!(ledger.reserve("b", "k", u64::MAX));
    ledger.configure(ResidentIndexBudget::Bytes(u64::MAX), Some(EIGHT_GIB));
    assert!(!ledger.reserve("c", "k", 0));
    assert_eq!(ledger.refusal_count(), 1);
}

#[test]
fn owners_compare_by_bytes() {
    let ledger = bytes_ledger(1_000);
    assert!(ledger.reserve("caf\u{E9}", "k", 600));
    assert!(!ledger.reserve("cafe\u{301}", "k", 600));
    assert_eq!(ledger.reserved_bytes_for("cafe\u{301}"), 0);
    assert_eq!(ledger.reserved_bytes_for("caf\u{E9}"), 600);
    ledger.release_all("cafe\u{301}");
    assert_eq!(ledger.reserved_bytes(), 600);
}

#[test]
fn concurrent_reserves_hold_the_cap() {
    let ledger = Arc::new(bytes_ledger(100));
    let handles: Vec<_> = (0..8)
        .map(|t| {
            let ledger = Arc::clone(&ledger);
            std::thread::spawn(move || {
                (0..125)
                    .filter(|i| ledger.reserve(&format!("o{t}"), &format!("k{i}"), 1))
                    .count()
            })
        })
        .collect();
    let admitted: usize = handles.into_iter().map(|h| h.join().unwrap()).sum();
    assert_eq!(admitted, 100);
    assert_eq!(ledger.reserved_bytes(), 100);
    assert_eq!(ledger.refusal_count(), 900);
}
