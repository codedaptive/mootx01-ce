// codechi:test zit
//! Tests for `ResidentIndexBudget::ceiling_bytes`, which resolves the cap of
//! the process-wide `ResidentMemoryLedger` (PERSISTENCEKIT_SPEC I-22a).
//!
//! The budget resolves to the correct byte ceiling for fixed literal inputs so
//! the Swift port can assert the same literals and any divergence shows up
//! as a failing test rather than as silent result divergence.
//!
//! Fixed literals (both ports assert these exact numbers):
//!   - SystemFraction(0.25) against 8 GiB physical RAM → 2_147_483_648 bytes
//!   - Unbounded → None regardless of physical RAM
//!   - Bytes(n) → Some(n) independent of physical RAM detection
//!   - SystemFraction against undetectable platform (None) → None

use persistence_kit::ResidentIndexBudget;

// ─────────────────────────────────────────────────────────────────────────────
// ceiling_bytes: fixed-literal cross-port agreement
// ─────────────────────────────────────────────────────────────────────────────

/// SystemFraction(0.25) resolved against exactly 8 GiB (8_589_934_592 bytes)
/// must produce exactly 2_147_483_648 bytes (one quarter of 8 GiB).
///
/// This is the PRIMARY cross-port agreement literal. The Swift port asserts the
/// same value against the same input, so a formula drift in either port fails here.
///
/// Why 8 GiB: it is a power-of-two multiple of a rational, so `8_589_934_592 *
/// 0.25` is exactly representable as f64 and the cast to u64 is lossless. The
/// value is also realistic (a common test-machine configuration).
#[test]
fn system_fraction_quarter_against_8gib_is_exact_literal() {
    // 8 GiB in bytes — the canonical cross-port agreement input.
    let physical_ram: u64 = 8_589_934_592;
    let budget = ResidentIndexBudget::SystemFraction(0.25);
    // 8_589_934_592 × 0.25 = 2_147_483_648.0 exactly (both factors are
    // representable powers-of-two; no rounding). Both ports assert this literal.
    let ceiling = budget.ceiling_bytes(Some(physical_ram));
    assert_eq!(
        ceiling,
        Some(2_147_483_648),
        "SystemFraction(0.25) against 8 GiB must produce exactly 2_147_483_648 bytes"
    );
}

/// Unbounded resolves to None for every physical RAM value, including None
/// (undetectable platform). None means no cap: the ledger admits every charge.
#[test]
fn unbounded_resolves_to_none_regardless_of_ram() {
    let budget = ResidentIndexBudget::Unbounded;
    assert_eq!(
        budget.ceiling_bytes(None),
        None,
        "Unbounded must produce None when platform RAM is undetectable"
    );
    assert_eq!(
        budget.ceiling_bytes(Some(0)),
        None,
        "Unbounded must produce None even when reported RAM is zero"
    );
    assert_eq!(
        budget.ceiling_bytes(Some(8_589_934_592)),
        None,
        "Unbounded must produce None regardless of physical RAM amount"
    );
}

/// Bytes(n) is an absolute ceiling independent of physical RAM. It is honoured
/// even when the platform cannot detect RAM (None) and even when the detected
/// value is zero. Discarding an explicitly configured ceiling because detection
/// failed would leave the operator with no cap — the opposite of their intent.
///
/// Cross-port assertion: `.bytes(N)` returns N for any physicalMemoryBytes, as in the Swift port.
#[test]
fn bytes_ceiling_is_independent_of_physical_ram() {
    let budget = ResidentIndexBudget::Bytes(16_000_000);
    // Undetectable platform (None physical RAM) — ceiling is still honoured.
    assert_eq!(
        budget.ceiling_bytes(None),
        Some(16_000_000),
        "Bytes ceiling must be honoured even when physical RAM is undetectable"
    );
    // Zero reported RAM (silent detection failure) — ceiling is still honoured.
    assert_eq!(
        budget.ceiling_bytes(Some(0)),
        Some(16_000_000),
        "Bytes ceiling must be honoured when reported RAM is zero"
    );
    // Normal detection — same ceiling.
    assert_eq!(
        budget.ceiling_bytes(Some(8_589_934_592)),
        Some(16_000_000),
        "Bytes ceiling must be independent of detected physical RAM"
    );
}

/// SystemFraction on an undetectable platform (physical_ram = None) must
/// resolve to None, not a zero or guessed constant. A zero ceiling would
/// degrade every estate on the platform; a guessed constant could be wrong
/// in either direction. The safe answer is no cap (fail-open).
#[test]
fn system_fraction_undetectable_platform_resolves_to_none() {
    let budget = ResidentIndexBudget::SystemFraction(0.25);
    assert_eq!(
        budget.ceiling_bytes(None),
        None,
        "SystemFraction on an undetectable platform must not impose a cap (fail-open)"
    );
}

/// `ResidentIndexBudget::default()` is SystemFraction(0.25): the cap
/// `ResidentMemoryLedger::shared()` starts at, matching the Swift
/// `ResidentMemoryLedger.shared` starting budget.
#[test]
fn resident_index_budget_default_is_system_fraction_quarter() {
    assert_eq!(
        ResidentIndexBudget::default(),
        ResidentIndexBudget::SystemFraction(0.25),
        "ResidentIndexBudget::default() must be SystemFraction(0.25)"
    );
}
