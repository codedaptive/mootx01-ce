// GroundedSynthesisTests+Provenance.swift
//
// GroundedSynthesisTests: the provenance gate and the scoring-evidence gate.
// Lock use follows the ISOLATION note in GroundedSynthesisTests.swift.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
@testable import CognitionKit
import CognitionKitTestSupport

extension GroundedSynthesisTests {

    /// Provenance-restricted rows are silently removed from the synthesis
    /// pool when `excludeProvenanceSensitive: true`. The gate decodes the
    /// sensitivity field (provenance bits 30-35) with
    /// `Sensitivity.failClosed(provenance:)`. The recall-frame adjective filter
    /// covers adjective bits 6-11, not that field. A restricted row must not appear in
    /// `keyInsights`; a normal row in a mixed estate must survive.
    /// Twin of Rust `gs6_provenance_gate_excludes_restricted_rows`.
    @Test("provenance-restricted rows absent when excludeProvenanceSensitive enabled")
    func provenanceRestrictedRowAbsentWhenGateEnabled() async throws {
        try await withSharedCognitionLock {
            // A normal row, which must survive the gate, and a
            // provenance-restricted one, which must be excluded. `capture`
            // writes the provenance sensitivity raw value at bits 30-35.
            let rows = lab([
                "classified aardvark synthesis normaltoken",
                "classified aardvark synthesis restrictedtoken",
            ], provenance: [
                Int64(LocusKit.Sensitivity.normal.rawValue) << 30,
                Int64(LocusKit.Sensitivity.restricted.rawValue) << 30,
            ])

            let input = GroundedSynthesis.Input(
                frame: LocusKit.RecallFrame(filterChain: [.unconfirmed]),
                now: now,
                excludeProvenanceSensitive: true)
            let out = try await run(input, over: rows)

            // Only the normal row feeds synthesis; restricted is silently removed.
            #expect(out.drawerCount == 1,
                    "restricted row must be removed; only 1 normal row survives")
            let allInsights = out.context.keyInsights.joined(separator: " ")
            #expect(allInsights.contains("normaltoken"),
                    "normal row content must appear in keyInsights")
            #expect(!allInsights.contains("restrictedtoken"),
                    "restricted row content must not appear in keyInsights")
        }
    }

    /// Rows: (provenance word, admitted). The Rust twin carries the same rows.
    @Test("public provenance gate admits only normal and elevated, fails closed",
          arguments: [
              (Int64(0) << 30, true),                  // normal
              (Int64(16) << 30, true),                 // elevated
              ((Int64(16) << 30) | (2 << 36), true),   // enrichment bits above 35 ignored
              (Int64(32) << 30, false),                // restricted
              (Int64(48) << 30, false),                // secret
              (Int64(8) << 30, false),                 // undeclared raw
              (Int64(63) << 30, false),                // undeclared
              (Int64(-1), false),                      // every bit set: field reads 63
          ] as [(Int64, Bool)])
    func publicProvenanceGateFailsClosed(provenance: Int64, admitted: Bool) {
        #expect(GroundedSynthesis.publicCaptureProvenance(provenance) == admitted)
    }

    /// The scoring-evidence gate — the DEGRADED contract. When lane-B hits
    /// carry no scoring evidence (BM25 / Hamming / dense cosine), the gate
    /// drops them: their order is recency, not relevance, and admitting it
    /// would resurrect the recency-dominance failure. Hybrid grounding then
    /// behaves EXACTLY like lexical-only grounding — same pool, term match
    /// leading. The LIVE-lane reach guarantee (non-term rows admitted below
    /// term matches) is exercised where scoring providers exist: the live
    /// product (benchmark trial 5). Twin of Rust
    /// `gs5_scored_lane_degraded_contract_equals_lexical_only`. The estate
    /// here has no scoring provider, so its scored lane is the degraded one;
    /// the pinned invariants are the ones that hold with a live lane too: the
    /// term match leads, and the pool never SHRINKS below the lexical reach.
    @Test("scored lane never shrinks the pool; term match leads")
    func scoredLaneNeverShrinksPoolAndTermMatchLeads() async throws {
        try await withSharedCognitionLock {
            let rows = lab([
                "daguerreotype vintage cameras photography collection",  // matches cue terms
                "modern digital exhibition display",                     // 0 term matches
                "contemporary art installation space",                   // 0 term matches
            ])
            let cueTerms = ["daguerreotype", "vintage", "cameras"]

            let lexicalOnly = try await run(
                .init(
                    frame: LocusKit.RecallFrame(filterChain: [.unconfirmed]),
                    now: now,
                    cueTerms: cueTerms,
                    cap: 20),
                over: rows)
            #expect(lexicalOnly.drawerCount == 1,
                    "lexical-only grounding reaches only the term match")

            let hybrid = try await run(
                .init(
                    frame: LocusKit.RecallFrame(filterChain: [.unconfirmed]),
                    now: now,
                    cueTerms: cueTerms,
                    cap: 20,
                    query: "daguerreotype vintage cameras"),
                over: rows)
            #expect(hybrid.drawerCount >= lexicalOnly.drawerCount,
                    "the scored lane must never shrink the pool below lexical reach")
            #expect(hybrid.context.keyInsights.first?.contains("daguerreotype") == true,
                    "the term match must lead the hybrid ranking")
        }
    }
}
