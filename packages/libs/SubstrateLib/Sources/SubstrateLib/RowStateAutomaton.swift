// RowStateAutomaton.swift
//
// Row-state finite-state automaton per cookbook § 9.
//
// Every row in an estate sits in exactly one state at any time.
// The automaton specifies which transitions are legal, which
// states are reachable, and which combinations of bitmap fields
// are forbidden (I-22). The cookbook proves three properties:
//
//   reachability: every state is reachable from `pending` (the start of
//                 proposals; other nouns start in `active`) via legal verbs.
//   liveness:     no state is a dead-end (every state has at
//                 least one outgoing transition or is terminal).
//   safety:       no legal sequence of verbs produces a forbidden
//                 combination of bitmap fields.
//
// CONSTITUTIONAL: row-state changes are gated by two tables: § 9 for
// RowVerb transitions, § 10 for Substrate.mutate/withdraw verb edges.
// A (from, verb) pair absent from its applicable table is rejected.
//
// LocusKit's writes (mutateAdjective among them) reach this automaton
// through `AuditGate.admit`, which calls `RowStateAutomaton.validate`
// before committing; validate is the cookbook § 9.9 state validator.

import Foundation
import SubstrateTypes

// The ten row states per cookbook § 9.1 / § 2.3 have scale-gapped raw
// values with cluster boundaries at 0 / 16 / 32, so cluster membership is
// `cluster(s) = (s >> 4) & 0x3`.
// Cluster A: active=0, pending=1, contested=2, accepted=3
// Cluster B: superseded=16, decayed=17, withdrawn=18, expired=19
// Cluster C: rejected=32, tombstoned=33
//
// RowState, RowVerb, and RowStateError are defined in SubstrateTypes.
// This file keeps the § 10 verb-edge table and `ForbiddenCombinations.check`;
// the § 9 table is in RowStateAutomaton+Transitions.swift and `validate` in
// RowStateAutomaton+Validate.swift.
//
// Kept whole past 150 lines: `canTransition` shares the fileprivate `VerbKey`
// and `verbTable`, and `ForbiddenCombinations` stays in this file because the
// Guardian scans this path for its @guardian-pair sentinels
// (tools/guardian/Sources/guardian/main.swift:67-68).

/// Holds both transition tables: § 9 for RowVerb transitions and
/// § 10 for Substrate.mutate/withdraw verb edges. An entry absent
/// from the applicable table is illegal.
///
/// Source: cookbook §§ 9.3, 10; SPEC § 5.2.
public enum RowStateAutomaton {

    // MARK: - § 10 verb-edge predicate
    //
    // The § 10 table is the MutationKind/withdraw verb-edge predicate,
    // read only by Substrate.mutate and Substrate.withdraw.
    // The § 9 `transition(from:on:)` (RowStateAutomaton+Transitions.swift) is for RowVerb transitions,
    // read through validate by AuditGate and LocusKit's estate verbs.
    // Both tables share RowState and agree on every shared edge.
    // SPEC § 5.2 names the eight § 10 edges with no § 9 RowVerb key.
    //
    // S-3 enforcement: `(.accepted, "expunge")` is intentionally
    // absent from `verbTable`, as `(.accepted, .tombstone)` is from the
    // enum-keyed `transitions` table (RowStateAutomaton+Transitions.swift). Cookbook § 9.3, § 9.4 S-3: an
    // accepted row is never expunged while it is accepted. S-3 bars
    // only this direct edge; a row that has left accepted (for example
    // to contested, whose `(.contested, "expunge")` edge is in the table
    // below) is expunged from its new state.

    /// Returns true iff `(from, viaVerb) → to` is a legal § 10 verb edge.
    /// Used by Substrate.mutate and withdraw, not for § 9 RowVerb transitions.
    /// A rejected row admits only expunge to tombstoned (S-16).
    public static func canTransition(from: RowState,
                                      to: RowState,
                                      viaVerb verb: String) -> Bool {
        return verbTable[VerbKey(from, verb)] == to
    }

    fileprivate struct VerbKey: Hashable {
        let s: RowState
        let v: String
        init(_ s: RowState, _ v: String) { self.s = s; self.v = v }
    }

    // § 10 MutationKind/withdraw verb edges (SPEC § 5.2).
    // Rejected's only edge is expunge → tombstoned (S-16).
    fileprivate static let verbTable: [VerbKey: RowState] = [
        VerbKey(.active, "contest"):            .contested,
        VerbKey(.active, "supersede"):          .superseded,
        VerbKey(.active, "withdraw"):           .withdrawn,
        VerbKey(.active, "expunge"):            .tombstoned,
        VerbKey(.active, "decay"):              .decayed,
        VerbKey(.active, "expire"):             .expired,
        VerbKey(.pending, "confirm"):           .accepted,
        VerbKey(.pending, "reject"):            .rejected,
        VerbKey(.pending, "contest"):           .contested,
        VerbKey(.pending, "automated_confirm"): .accepted,
        VerbKey(.pending, "actuator_confirm"):  .accepted,
        VerbKey(.pending, "withdraw"):          .withdrawn,
        VerbKey(.pending, "expunge"):           .tombstoned,
        VerbKey(.contested, "confirm"):         .accepted,
        VerbKey(.contested, "reject"):          .rejected,
        VerbKey(.contested, "supersede"):       .superseded,
        VerbKey(.contested, "withdraw"):        .withdrawn,
        // A contested row is expunged from contested (cookbook § 9.3
        // δ(contested, expunge) = tombstoned); shares the § 9 edge
        // (.contested, .tombstone). S-3 does not bar it: only accepted is closed.
        VerbKey(.contested, "expunge"):         .tombstoned,
        VerbKey(.accepted, "contest"):          .contested,
        VerbKey(.accepted, "supersede"):        .superseded,
        VerbKey(.accepted, "withdraw"):         .withdrawn,
        VerbKey(.accepted, "decay"):            .decayed,
        VerbKey(.superseded, "withdraw"):       .withdrawn,
        VerbKey(.superseded, "expunge"):        .tombstoned,
        VerbKey(.superseded, "lineage_advance"):.decayed,
        // revive surface (§9.3): every Cluster-B state confirms back to
        // active. The superseded lineage-conflict rule is enforced in
        // LocusKit's revive guard, not here (this table is stateless).
        VerbKey(.superseded, "confirm"):        .active,
        VerbKey(.decayed, "withdraw"):          .withdrawn,
        VerbKey(.decayed, "expunge"):           .tombstoned,
        VerbKey(.decayed, "confirm"):           .active,
        VerbKey(.withdrawn, "confirm"):         .active,
        VerbKey(.withdrawn, "expunge"):         .tombstoned,
        VerbKey(.expired, "withdraw"):          .withdrawn,
        VerbKey(.expired, "expunge"):           .tombstoned,
        VerbKey(.expired, "confirm"):           .active,
        VerbKey(.rejected, "expunge"):          .tombstoned,
    ]
}

/// Forbidden combinations per I-22 (cookbook § 2.8 + § 9.5).
///
/// These are the bit patterns that are mathematically reachable
/// in the bitmap encoding but semantically incoherent. Any combination
/// not listed here is legal.
public enum ForbiddenCombinations {

    /// Check whether the supplied (state, fields) tuple is legal.
    /// Throws on violation. Cookbook § 9.5 (forbidden combinations, I-22).
    ///
    /// Adjective bitmap layout (cookbook §2.3): four 6-bit fields per
    /// Int64, state at bits 0-5, sensitivity at 6-11, exportability at
    /// 12-17 and trust at 18-23, plus a 3-bit flags field at bits 24-26
    /// (see Vocabulary.basis).
    public static func check(state: RowState,
                              fields: BitmapFields) throws {
        // ──────────────────────────────────────────────────────────────
        // The Guardian checks the literals below against the enum cases they
        // name (tools/guardian/README.md, singleton-raw mode).
        //
        // The raw integer literals below (48, 32, 3) duplicate facts
        // owned in LocusKit/Adjectives.swift (cannot import: this tier
        // sits below LocusKit). These three values are the I-22 and S-1
        // invariant thresholds:
        //   48 = AdjectiveSensitivity.secret.rawValue  (I-22 lower bound)
        //   32 = AdjectiveExportability.public_.rawValue  (I-22 upper bound)
        //    3 = Trust.canonical.rawValue               (S-1 floor)
        //
        // Singleton-raw mode extracts each literal below and compares it with
        // the named enum case rawValue in LocusKit/Adjectives.swift. A
        // mismatch is reported as a file:line warning at desk time.
        // Backstop: LocusKit GuardianPairParityTests, section "Pairs 5-6",
        // pins the three raws above (48, 32, 3) against the same enum cases.
        // ──────────────────────────────────────────────────────────────
        //
        // I-22 (cookbook § 9.5, § 9.9): a secret row can never be
        // exportable. State-independent — holds for every row. Sensitivity
        // at bits 6-11 (secret = raw 48), exportability at 12-17 (public =
        // raw 32). Centralized here (I-25) so the write gate enforces it
        // on every mutation, not only where a consumer remembers to call a
        // separate validator.
        // @guardian-pair: i22-sensitivity-raw sensitivity == 48 <-> AdjectiveSensitivity.secret (rawValue ==)
        // @guardian-pair: i22-exportability-raw exportability == 32 <-> AdjectiveExportability.public_ (rawValue ==)
        let sensitivity = (fields.adjective >> 6) & 0x3F
        let exportability = (fields.adjective >> 12) & 0x3F
        if sensitivity == 48 && exportability == 32 {
            throw RowStateError.violatesInvariant(
                "I-22: secret row cannot be exportable (sensitivity=secret + exportability=public)")
        }

        // S-1 (SPEC § 5.2; extends cookbook § 9.5 accepted/verbatim; trust codes
        // cookbook § 2.3): accepted ⇒ trust is canonical, derived or proposed.
        // Adjective bits 18-23 encode trust (6-bit per §2.3);
        // canonical = raw 3, derived = raw 4, proposed = raw 5 per the
        // cookbook §2.3 trust codes.
        if state == .accepted {
            // raw 3 = Trust.canonical. The declared trust set is AuditTrust
            // (AuditGate.swift), which mirrors LocusKit/Adjectives.swift Trust;
            // cannot import: layer below LocusKit. Raws 0-2 (verbatim,
            // observed, imported) are below canonical. Ambient (6) is declared
            // (cookbook §2.6) but refused (SPEC § 5.2). An undeclared raw (7-63,
            // cookbook §2.3) is above proposed, so the upper bound refuses it too.
            let trust = (fields.adjective >> 18) & 0x3F
            // @guardian-pair: s1-trust-threshold trust < 3 <-> Trust.canonical (rawValue ==)
            if trust < 3 || trust > UInt64(AuditTrust.proposed.rawValue) {
                throw RowStateError.violatesInvariant(
                    "S-1: accepted row must have trust canonical, derived or proposed")
            }
        }

        // S-2 (SPEC § 5.2; state codes cookbook § 2.3): withdrawn / rejected
        // encode distinct state values; assert defensively against
        // corrupted input. Adjective bits 0-5 encode state per
        // §2.3 scale-gapped layout: withdrawn=18, rejected=32.
        if state == .withdrawn || state == .rejected {
            let raw = fields.adjective & 0x3F
            if state == .withdrawn && raw != RowState.withdrawn.rawValue {
                throw RowStateError.violatesInvariant(
                    "S-2: withdrawn state must encode state=\(RowState.withdrawn.rawValue)")
            }
            if state == .rejected && raw != RowState.rejected.rawValue {
                throw RowStateError.violatesInvariant(
                    "S-2: rejected state must encode state=\(RowState.rejected.rawValue)")
            }
        }

        // S-3 (cookbook § 9.3, § 9.4): accepted MUST NOT transition to
        // tombstoned — enforced by the § 9 lifecycle table; no
        // field-level invariant to check.

        // S-4 (SPEC § 5.2): sensitivity ceiling for accepted.
        // Adjective bits 6-11 encode sensitivity (6-bit per §2.3);
        // accepted rows must have sensitivity ≤ elevated (raw 16
        // per the §2.8 verification table).
        if state == .accepted {
            // raw 16 = AdjectiveSensitivity.elevated; LocusKit/Adjectives.swift
            // is the source of truth (cannot import: layer below LocusKit).
            let sens = (fields.adjective >> 6) & 0x3F
            if sens > 16 {
                throw RowStateError.violatesInvariant(
                    "S-4: accepted row must have sensitivity <= elevated")
            }
        }

        // S-5: cookbook § 9.5 sets no invariant on a tombstoned row's flag bits.
        // dreaming_recalc_required (adjective bit 26, cookbook § 2.3) is a
        // worklist marker set by LocusKit's expunge; no drain clears it
        // (BUG K-628), so it is not checked at mutation time.
        // Bitmaps are audit substrate and persist through tombstone; expunge sets
        // the content blob to nil and leaves the metadata in place.
        // The tombstone gate is a § 9 lifecycle table edge, not a field check;
        // S-3 (SPEC § 5.2) also lives in the § 10 table and Substrate.expunge.
        // S-1, S-2 and S-4 are applied above.
    }
}
