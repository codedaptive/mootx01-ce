// ConflictProjection.swift
//
// Deterministic Contradiction Projection v0.1 — the substrate core
// (contract: docs/reference/SUBSTRATEML_SPEC.md § 5.27). Pure value types and pure functions: no database, clock,
// network, locale, or random dependency anywhere in this primitive's files.
//
// The mathematical contract: a set of claims C is contradictory under
// rule set R exactly when R ∪ C is unsatisfiable. v0.1 proves the
// pairwise functional-dependency subset — same canonical key + same
// dimension + overlapping scope/time + mutually exclusive normalized
// values — and reports everything weaker as candidate evidence, never
// proof. Retrieval proposes; typed constraints prove; provenance
// explains; humans settle truth.
//
// The lexical ConflictCue (ConflictCue.swift) is independent of this
// module: its output is candidate evidence for review, not proof.
//
// Canonical values, outcome classes, reason codes, and stable identities
// are pinned byte for byte by the golden corpus.

import Foundation
import CryptoKit

// MARK: - Evaluator

/// Pairwise pure evaluation (SUBSTRATEML_SPEC §5.27, Outcome precedence).
/// Storage- and tunnel-independent: accepted-supersession context is a
/// caller-supplied boolean (the caller resolves tunnels; this stays pure).
public enum ConflictEvaluator {

    public static func evaluate(
        _ a: ConflictSignature,
        _ b: ConflictSignature,
        registry: ConflictRuleRegistry,
        acceptedSupersession: Bool = false
    ) -> ConflictOutcome {
        func outcome(_ kind: ConflictOutcomeKind, _ reasons: [ConflictReason]) -> ConflictOutcome {
            ConflictOutcome(
                kind: kind,
                resultID: ConflictIdentity.pairID(a.stableID, b.stableID),
                ruleID: a.ruleID,
                ruleVersion: a.ruleVersion,
                key: a.key,
                dimension: a.dimension,
                sourceDrawerIDs: [a.sourceDrawerID, b.sourceDrawerID].sorted(),
                valueDigests: [
                    ConflictIdentity.sha256Hex("dcp1|value|" + a.value.canonicalBytes),
                    ConflictIdentity.sha256Hex("dcp1|value|" + b.value.canonicalBytes),
                ].sorted(),
                temporalBases: [
                    a.validity.canonicalBytes, b.validity.canonicalBytes,
                ].sorted(),
                reasons: reasons)
        }

        // 1. InvalidInput: malformed temporal basis, empty identity
        //    fields, or withdrawn/rejected standing offered as input
        //    (projection filters these; receiving one is a contract
        //    violation, not a silent skip).
        if a.validity.isMalformed || b.validity.isMalformed
            || a.key.isEmpty || b.key.isEmpty
            || a.sourceDrawerID.isEmpty || b.sourceDrawerID.isEmpty
            || a.status == .withdrawn || a.status == .rejected
            || b.status == .withdrawn || b.status == .rejected {
            return outcome(.invalidInput, [.parseAmbiguous])
        }

        // 2. Irrelevant: different coordinate (key or dimension).
        let keyA = ConflictNormalize.dimensionKey(a.key)
        let keyB = ConflictNormalize.dimensionKey(b.key)
        let dimA = ConflictNormalize.dimensionKey(a.dimension)
        let dimB = ConflictNormalize.dimensionKey(b.dimension)
        if keyA != keyB {
            return outcome(.irrelevant, [.scopeMismatch])
        }
        if dimA != dimB {
            return outcome(.irrelevant, [.scopeMismatch])
        }

        var reasons: [ConflictReason] = [.sameCoordinate]

        // No registered rule (nil lookup, the spec's `UnknownRule` case)
        // is CandidateReview: a lexical or unregistered dimension can never
        // prove.
        guard let rule = registry.rule(forDimension: a.dimension) else {
            return outcome(.candidateReview, reasons + [.ruleUnknown])
        }

        // 3. Agreement: equivalent normalized values.
        if a.value.isEquivalent(to: b.value) {
            return outcome(.agreement, reasons + [.valueEquivalent])
        }

        // 4. CompatiblePlurality: the rule permits both.
        switch rule.cardinality {
        case .set, .bag:
            return outcome(.compatiblePlurality, reasons + [.cardinalityMulti])
        case .unknown:
            return outcome(.candidateReview, reasons + [.ruleUnknown])
        case .single:
            break
        }

        // 5. HistoricalSuccession: accepted ordering, or disjoint
        //    validity, makes both historically coherent. Recency alone
        //    is NEVER supersession — the flag comes from an accepted
        //    tunnel resolved by the caller.
        if acceptedSupersession {
            return outcome(.historicalSuccession, reasons + [.acceptedSupersession])
        }
        switch a.validity.overlaps(b.validity) {
        case .some(false):
            return outcome(.historicalSuccession, reasons + [.validityDisjoint])
        case .some(true):
            reasons.append(.validityOverlap)
        case .none:
            // Unknown validity: v0.1 policy `unknown-pair-concurrent`
            // (SUBSTRATEML_SPEC §5.27, Time semantics) — BOTH unknown is
            // treated as concurrent with the
            // reason recorded; unknown-vs-known stays review.
            if case .unknown = a.validity, case .unknown = b.validity {
                reasons.append(.validityUnknown)
            } else {
                return outcome(.candidateReview, reasons + [.validityUnknown])
            }
        }

        // 6. ProvenContradiction: single-valued, non-equivalent,
        //    concurrent.
        return outcome(.provenContradiction, reasons + [.valuesExclusive])
    }
}
