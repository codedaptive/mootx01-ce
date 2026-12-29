import Foundation
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

/// Validates a proposed `State` transition against cookbook §9.2 via
/// `SubstrateLib.RowStateAutomaton`, the single canonical implementation
/// of the row-state finite-state automaton. SubstrateLib owns the
/// cookbook § 9 lifecycle transition table; LocusKit consumes it.
///
/// This is a pure function — no I/O, no side effects. An illegal transition
/// surfaces as a thrown error. No production path calls it: writes are
/// admitted by SubstrateLib's `AuditGate.admit`, which runs the same
/// automaton. S-3 (cookbook §9.5: Accepted MUST NOT transition to
/// Tombstoned) is enforced by the cookbook § 9 lifecycle transition table, which has no
/// entry for it.
///
/// This overload validates transition legality only. Field-level invariants
/// (S-1: Accepted admits only trust Canonical, Derived or Proposed, raw 3-5;
/// forbidden bitmap combinations per I-22) are checked by the
/// `targetingFields:` overload below.
public enum DrawerStateValidator {

    /// Validate a proposed state transition.
    ///
    /// - Parameters:
    ///   - from: current state of the row.
    ///   - to: proposed new state. Must equal the state produced by
    ///     applying `via` to `from` per cookbook §9.2's transition map.
    ///   - via: the verb initiating the transition. Use `RowVerb` cases
    ///     directly (cookbook canonical verb namespace).
    /// - Throws: `LocusKitError.disciplineViolation` if the `(from, via)`
    ///   pair has no entry in cookbook §9.2 OR if the entry's target
    ///   state differs from the passed `to`.
    public static func validate(
        from: State,
        to: State,
        via: RowVerb
    ) throws {
        // Map LocusKit.State to SubstrateTypes.RowState (raws identical
        // per cookbook §2.3; both use the scale-gapped layout).
        guard let priorRowState = RowState(rawValue: UInt8(from.rawValue)) else {
            throw LocusKitError.disciplineViolation(
                from: from.rawValue,
                to: to.rawValue,
                reason: "internal: cannot bridge State.\(from) (raw \(from.rawValue)) to RowState"
            )
        }
        // Cookbook §9.2 transition lookup — Option<RowState>.
        guard let nextRowState = RowStateAutomaton.transition(from: priorRowState, on: via) else {
            throw LocusKitError.disciplineViolation(
                from: from.rawValue,
                to: to.rawValue,
                reason: "no legal transition \(from) via .\(via) in cookbook §9.2"
            )
        }
        // Verb determines target; the caller's `to` must agree.
        guard Int(nextRowState.rawValue) == to.rawValue else {
            throw LocusKitError.disciplineViolation(
                from: from.rawValue,
                to: to.rawValue,
                reason: "verb .\(via) from \(from) produces \(nextRowState) (raw \(nextRowState.rawValue)), not \(to)"
            )
        }
    }

    /// Validates the transition and the field-level invariants (S-1) in one
    /// shot. Routes through SubstrateLib's
    /// `RowStateAutomaton.validate(from:on:targetingFields:)` which
    /// composes `transition()` with `ForbiddenCombinations.check`,
    /// enforcing cookbook §9.5 (accepted is for proposals: the store-level
    /// check admits trust canonical, derived or proposed, raw 3-5, and refuses
    /// every other raw) and §9.5.2 (withdrawn/rejected raw-value invariants).
    /// The `accept` pre-check in `Estate.mutate` (`Estate+mutate.swift`) enforces the same set, so
    /// the verb and the store gate refuse the same rows.
    ///
    /// No Swift caller in the repository uses this overload. The
    /// 3-argument overload above is the one `StateTransitionTests` calls.
    ///
    /// - Parameters:
    ///   - from: current state of the row.
    ///   - to: proposed new state.
    ///   - via: the verb initiating the transition.
    ///   - fields: POST-WRITE BitmapFields (caller MUST pass the
    ///     adjective bitmap with the new state already encoded in
    ///     bits 0–5; SubstrateLib's S-2 check reads back the state
    ///     from the bitmap and asserts it matches the next state).
    /// - Throws: `LocusKitError.disciplineViolation` on illegal
    ///   transition OR on field invariant violation. Invariant
    ///   violations surface with `reason` prefixed `"invariant violation: "`.
    public static func validate(
        from: State,
        to: State,
        via: RowVerb,
        targetingFields fields: BitmapFields
    ) throws {
        guard let priorRowState = RowState(rawValue: UInt8(from.rawValue)) else {
            throw LocusKitError.disciplineViolation(
                from: from.rawValue,
                to: to.rawValue,
                reason: "internal: cannot bridge State.\(from) (raw \(from.rawValue)) to RowState"
            )
        }

        let nextRowState: RowState
        do {
            nextRowState = try RowStateAutomaton.validate(
                from: priorRowState, on: via, targetingFields: fields)
        } catch RowStateError.illegalTransition(let s, let v) {
            throw LocusKitError.disciplineViolation(
                from: from.rawValue,
                to: to.rawValue,
                reason: "no legal transition \(s) via .\(v) in cookbook §9.2"
            )
        } catch RowStateError.violatesInvariant(let msg) {
            throw LocusKitError.disciplineViolation(
                from: from.rawValue,
                to: to.rawValue,
                reason: "invariant violation: \(msg)"
            )
        }

        // Verb determines target; the caller's `to` must agree.
        guard Int(nextRowState.rawValue) == to.rawValue else {
            throw LocusKitError.disciplineViolation(
                from: from.rawValue,
                to: to.rawValue,
                reason: "verb .\(via) from \(from) produces \(nextRowState) (raw \(nextRowState.rawValue)), not \(to)"
            )
        }
    }
}
