// ExclusionReasonCrossPortTests+CrossPortProof.swift
// ExclusionReasonCrossPortTests: cross-port fixture sections, proof acceptance and refusals (suite declared in ExclusionReasonCrossPortTests.swift).

import FactExtractionKit
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import GeniusLocusKit

extension ExclusionReasonCrossPortTests {
    @Test("the Swift section of the cross-port fixture is what this port writes")
    func swiftSectionIsWhatThisPortWrites() throws {
        let f = try CrossPort.load()
        let written = try Self.swiftProduced(f)
        let encoded = try written.map { String(decoding: try DerivationIdentity.canonicalData($0), as: UTF8.self) }
        let stored = try CrossPort.decoded(f.swiftProduced)
        let same = stored.count == written.count && zip(stored, written).allSatisfy { ReceivedText.equal(value: $0, $1) }
        let printed = String(decoding: try JSONSerialization.data(withJSONObject: encoded), as: UTF8.self)
        #expect(same, "swiftProduced is not what this port writes; it writes:\n\(printed)")
    }

    /// Rust's chunk negative, template selection and fact result (whose
    /// reason is the routing form around a scoped clause): the receipts are
    /// accepted here through the derived policies, the proof is accepted once
    /// both are, and the exclusions count current against the same base key.
    @Test("a Rust fact result's exclusion proof is accepted by this receiver's proof check")
    func rustFactResultProofIsAccepted() async throws {
        let f = try CrossPort.load()
        let envelopes = try CrossPort.decoded(f.rustProduced)
        #expect(envelopes.count == 3)
        let fact = try #require(envelopes.last)
        #expect(fact.coverage.reason.map { ReceivedText.stripPrefix($0, ExclusionReason.routingV3) != nil } == true)
        let bytes = f.sourceText.utf8.count
        let partial = try await Self.acceptReceipts(f, envelopes, accept: 1)
        #expect(try await GeniusLocusKit.validateQualificationProof(fact, rows: partial.rowStore, policies: f.policies,
                                                         sourceUTF8ByteCount: bytes) == .waiting,
                "the template selection is not accepted yet: the result waits")
        let storage = try await Self.acceptReceipts(f, envelopes, accept: 2)
        #expect(try await GeniusLocusKit.validateQualificationProof(fact, rows: storage.rowStore, policies: f.policies,
                                                         sourceUTF8ByteCount: bytes) == .valid)
        #expect(try await GeniusLocusKit.validateQualificationProof(fact, rows: storage.rowStore, policies: f.policies,
                                                         sourceUTF8ByteCount: bytes - 1) == .refused)
        let shapes: Set<String> = ["birthday", "work"]
        #expect(FactCoverageCounts.exclusionsCurrent(fact, shapes: shapes, currentBase: f.base))
        let changed = WorkKey(sourceRevision: f.revision, taskID: f.base.taskID, semanticRecipeID: f.base.semanticRecipeID,
                              catalogID: f.base.catalogID, targetPolicyRevision: f.basePolicyRevision + "-changed")
        #expect(!FactCoverageCounts.exclusionsCurrent(fact, shapes: shapes, currentBase: changed))
    }

    /// The same check on this port's own section, so the two directions are one rule.
    @Test("a Swift fact result's exclusion proof is accepted by this receiver's proof check")
    func swiftFactResultProofIsAccepted() async throws {
        let f = try CrossPort.load()
        let envelopes = try Self.swiftProduced(f)
        let fact = try #require(envelopes.last)
        let bytes = f.sourceText.utf8.count
        let none = try await Self.acceptReceipts(f, envelopes, accept: 0)
        #expect(try await GeniusLocusKit.validateQualificationProof(fact, rows: none.rowStore, policies: f.policies,
                                                         sourceUTF8ByteCount: bytes) == .waiting)
        let storage = try await Self.acceptReceipts(f, envelopes, accept: 1)
        #expect(try await GeniusLocusKit.validateQualificationProof(fact, rows: storage.rowStore, policies: f.policies,
                                                         sourceUTF8ByteCount: bytes) == .valid)
        #expect(FactCoverageCounts.exclusionsCurrent(fact, shapes: ["birthday", "work"], currentBase: f.base))
    }

    /// The receipt and proof refusals, each
    /// fed the exact input it refuses, against Rust's receipts accepted here.
    /// Rust twins: `exclusion_cross_port_tests::receipt_refusals` and the
    /// scoped-receipt test in `fact_qualification_derivation`.
    @Test("each receipt and proof refusal refuses its input")
    func receiptRefusals() async throws {
        let f = try CrossPort.load()
        let envelopes = try CrossPort.decoded(f.rustProduced)
        let (chunk, fact) = (envelopes[0], envelopes[2])
        let n = f.sourceText.utf8.count
        // A chunk negative filed under the base whole-source key gets no policy.
        let atBase = try DerivationResult(workKey: f.base, producerDeviceID: chunk.producerDeviceID, packageID: chunk.packageID,
            providerRecipeID: chunk.providerRecipeID, qualityProfileID: chunk.qualityProfileID, outcome: chunk.outcome,
            coverage: chunk.coverage, artifactRefs: [], createdAt: 1_003)
        #expect(f.policies.policy(for: atBase) == nil)
        #expect(f.policies.policy(for: chunk) != nil)
        // A template-selection reason holding no valid selection is refused as
        // such, even with a whole-source coverage that would otherwise be ready.
        let all = FactShapeCatalog.shapes.map(\.id)
        let forged = try DerivationResult(workKey: f.base, producerDeviceID: "rust-peer", packageID: "classifier-package",
            providerRecipeID: "classifier-recipe", qualityProfileID: f.classifierProfile, outcome: .completeEmpty,
            coverage: DerivationCoverage(requestedShapeIDs: all, coveredRangesByShape: Dictionary(uniqueKeysWithValues: all.map {
                ($0, [SourceByteRange(start: 0, end: n)]) }), complete: true,
                reason: #"template-selection-v1:["catalog",["b","a"],{"start":0,"end":4}]"#),
            artifactRefs: [], createdAt: 1_004)
        let empty = try await Self.acceptReceipts(f, envelopes, accept: 0)
        let store = DerivationStore(storage: empty)
        try await store.stage(forged)
        let prepared = try await store.prepare(resultID: forged.resultID,
            source: DerivationSourceSnapshot(revision: f.revision, text: f.sourceText), policy: f.policies.accepted[0])
        #expect(prepared.disposition == .invalid && prepared.reason == "invalid_template_selection")
        // A chunk scope is read in canonical numbers only.
        func scoped(_ reason: String) -> DerivationCoverage {
            DerivationCoverage(requestedShapeIDs: ["work"], coveredRangesByShape: ["work": [SourceByteRange(start: 0, end: 12)]],
                omittedRanges: [SourceByteRange(start: 12, end: n)], complete: true, reason: reason)
        }
        #expect(scoped("qualification-scope-v1:0:12").qualificationScope(sourceUTF8ByteCount: n) == SourceByteRange(start: 0, end: 12))
        for reason in ["qualification-scope-v1:+0:12", "qualification-scope-v1:-0:12", "qualification-scope-v1:00:12",
                       "qualification-scope-v1:0:012", "qualification-scope-v1:0:+12"] {
            #expect(scoped(reason).qualificationScope(sourceUTF8ByteCount: n) == nil, "\(reason)")
        }
        // The proof refusals, with both receipts accepted.
        let storage = try await Self.acceptReceipts(f, envelopes, accept: 2)
        let reason = try #require(fact.coverage.reason)
        let chunkDigest = try chunk.workKey.digest()
        func variant(reason: String, requested: [String]? = nil, revision: SourceRevision? = nil) throws -> DerivationResult {
            let shapes = requested ?? fact.coverage.requestedShapeIDs
            return try DerivationResult(workKey: WorkKey(sourceRevision: revision ?? fact.workKey.sourceRevision,
                    taskID: fact.workKey.taskID, semanticRecipeID: fact.workKey.semanticRecipeID,
                    catalogID: fact.workKey.catalogID, targetPolicyRevision: fact.workKey.targetPolicyRevision),
                producerDeviceID: fact.producerDeviceID, packageID: fact.packageID, providerRecipeID: fact.providerRecipeID,
                qualityProfileID: fact.qualityProfileID, outcome: fact.outcome,
                coverage: DerivationCoverage(requestedShapeIDs: shapes,
                    coveredRangesByShape: fact.coverage.coveredRangesByShape.filter { shapes.contains($0.key) },
                    omittedRanges: fact.coverage.omittedRanges, complete: fact.coverage.complete, reason: reason),
                artifactRefs: [], createdAt: fact.createdAt)
        }
        func check(_ result: DerivationResult) async throws -> QualificationProofCheck {
            try await GeniusLocusKit.validateQualificationProof(result, rows: storage.rowStore, policies: f.policies, sourceUTF8ByteCount: n)
        }
        #expect(try await check(try variant(reason: reason)) == .valid)
        #expect(reason.contains("@0:20="))
        let refused: [(String, DerivationResult)] = [
            // A scoped range other than the receipt's scope.
            ("range", try variant(reason: reason.replacingOccurrences(of: "@0:20=", with: "@0:19="))),
            // A selection whose coverage differs from the accepted receipt's.
            ("selection", try variant(reason: reason.replacingOccurrences(of: "meeting-v1", with: "meeting-v2"))),
            // A clause shape the result did not request.
            ("unrequested", try variant(reason: reason, requested: all.filter { $0 != "work" })),
            // A result for another source revision than the receipts': the
            // cited pointers name the receipts' revision, so this refuses.
            ("revision", try variant(reason: reason, revision: SourceRevision(estateID: f.estateId, sourceID: f.sourceId,
                contentDigest: String(repeating: "b", count: 64), contextRevision: "content-kind:0"))),
            // A whole clause citing a chunk receipt.
            ("whole cites chunk", try variant(reason: "qualified-exclusions-v2:\(chunkDigest)=birthday,work")),
        ]
        for (name, result) in refused {
            #expect(try await check(result) == .refused, "\(name)")
        }
        // A scoped clause citing a digest nothing accepted here waits for that
        // receipt; a refusal elsewhere in the same reason still wins.
        let unknown = reason.replacingOccurrences(of: chunkDigest, with: String(repeating: "c", count: 64))
        #expect(try await check(try variant(reason: unknown)) == .waiting)
        #expect(try await check(try variant(reason: unknown.replacingOccurrences(of: "meeting-v1", with: "meeting-v2")))
                == .refused)
        // A dangling pointer (the chunk receipt's row gone after it was
        // accepted) waits too.
        let dangling = try await Self.acceptReceipts(f, envelopes, accept: 2)
        _ = try await dangling.rowStore.delete(table: "derivation_results",
            where: .eq(Column(table: "derivation_results", name: "id"), .text(chunk.resultID)))
        #expect(try await dangling.rowStore.query(table: "derivation_acceptance",
            where: .eq(Column(table: "derivation_acceptance", name: "work_key_digest"), .text(chunkDigest)),
            orderBy: [], limit: 1, offset: nil).count == 1, "the pointer survives: this is the dangling case")
        #expect(try await GeniusLocusKit.validateQualificationProof(try variant(reason: reason), rows: dangling.rowStore,
                                                         policies: f.policies, sourceUTF8ByteCount: n) == .waiting)
    }
}
