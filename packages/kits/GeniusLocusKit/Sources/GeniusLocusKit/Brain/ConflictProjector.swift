// ConflictProjector.swift
//
// The typed lane's projection step: KGFacts → ConflictSignatures
// (the in-memory coordinate index, ConflictCoordinateIndex.swift, buckets signatures by
// (key, dimension) so evaluation is pairwise-within-bucket, never O(N²)
// over the whole fact table). Contract:
// docs/reference/SUBSTRATEML_SPEC.md § 5.27; the value/identity types live in
// SubstrateML/ConflictProjection.swift.
//
// This layer is PURE and deterministic: facts and per-drawer event times
// come in, signatures and diagnostics come out. No estate reads, no
// clock, no I/O — the estate-reading orchestration (drawer hydration,
// evaluator sweep, report lines) belongs to the estate seam, not this layer.

import Foundation
import LocusKit
import SubstrateML

/// KGFact → ConflictSignature projection (M0 §2). Pure functions only.
public enum ConflictProjector {

    /// Canonical scoped key for a fact's subject under a rule:
    /// `<domain>:<canonical subject>` where domain is the ruleID's second
    /// dot-component (`dim.person.employer` → `person`) and the canonical
    /// subject is NFC + trimmed + whitespace-collapsed + lowercased. The
    /// scope policy is exact-equal on this string (M0 §2), so two
    /// spellings of one entity collide only when their canonical forms
    /// match — entity RESOLUTION stays out of scope in v0.1.
    public static func conflictKey(ruleID: String, subject: String) -> String {
        let components = ruleID.split(separator: ".")
        let domain = components.count >= 2 ? String(components[1]) : "unknown"
        return "\(domain):\(ConflictNormalize.enumToken(subject))"
    }

    /// The evidence locator every projected signature carries for
    /// `factID`: `kgfact:<fact id>` — the signature's back-pointer to the
    /// KGFact it was projected from.
    ///
    /// One source of truth on purpose. `ConflictSweepCore.run` joins
    /// signatures back to their facts through this exact string to read
    /// each fact's own adjective sensitivity. If the projection site and
    /// the sweep built the format independently and ever drifted, every
    /// join would miss — and because an unresolvable sensitivity fails
    /// closed, every finding in the estate would silently redact to
    /// `.secret` with no error anywhere. Sharing one function makes that
    /// divergence unrepresentable.
    public static func evidenceLocator(forFactID factID: String) -> String {
        "kgfact:\(factID)"
    }

    /// Project `facts` into signatures under `registry`.
    ///
    /// - Parameters:
    ///   - facts: The scanned KGFacts (any state; filtering happens here
    ///     so the exclusion counts are visible in one place).
    ///   - eventTimeSecondsBySourceDrawer: Source-drawer event times in
    ///     EPOCH SECONDS (M0 §3 temporal bytes are `t:pt:<epoch-secs>`).
    ///     The caller owns the units conversion at the estate seam, and
    ///     this parameter name carries the unit to keep the KI-003 ms/secs
    ///     trap out of this layer. A drawer absent from the map projects
    ///     with `.unknown` validity (M0 §5).
    ///   - registry: The rule registry (v0.1 in production; tests may
    ///     pass bespoke registries).
    public static func project(
        facts: [KGFact],
        eventTimeSecondsBySourceDrawer: [String: Int64],
        registry: ConflictRuleRegistry
    ) -> ConflictProjectionResult {
        var diagnostics = ConflictProjectionDiagnostics()
        var signatures: [ConflictSignature] = []
        signatures.reserveCapacity(facts.count)

        for fact in facts {
            diagnostics.scanned += 1
            guard fact.state == .active else {
                diagnostics.inactive += 1
                continue
            }
            let dimension = ConflictNormalize.dimensionKey(fact.predicate)
            guard let rule = registry.rule(forDimension: dimension) else {
                diagnostics.unregistered += 1
                continue
            }
            guard let value = rule.normalize(fact.object) else {
                diagnostics.unparsed += 1
                continue
            }
            let validity: TemporalBasis
            if let seconds = eventTimeSecondsBySourceDrawer[fact.sourceDrawerID] {
                validity = .point(epochSeconds: seconds)
            } else {
                validity = .unknown
            }
            diagnostics.projected += 1
            signatures.append(ConflictSignature(
                key: conflictKey(ruleID: rule.ruleID, subject: fact.subject),
                dimension: rule.dimension,
                value: value,
                sourceDrawerID: fact.sourceDrawerID,
                // Transaction time: the fact's filing instant, floored to whole seconds.
                transactionTime: Int64(fact.filedAt.timeIntervalSince1970.rounded(.down)),
                validity: validity,
                status: .asserted,
                ruleID: rule.ruleID,
                ruleVersion: rule.version,
                extractorID: nil,
                evidenceLocator: Self.evidenceLocator(forFactID: fact.id)))
        }
        return ConflictProjectionResult(signatures: signatures, diagnostics: diagnostics)
    }
}
