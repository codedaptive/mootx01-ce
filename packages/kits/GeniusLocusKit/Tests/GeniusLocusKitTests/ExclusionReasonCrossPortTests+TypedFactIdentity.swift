// ExclusionReasonCrossPortTests+TypedFactIdentity.swift
// ExclusionReasonCrossPortTests: typed fact identity across ports (suite declared in ExclusionReasonCrossPortTests.swift).

import FactExtractionKit
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import GeniusLocusKit

extension ExclusionReasonCrossPortTests {
    // MARK: Typed fact identity across ports (2S21j)

    /// The fixture's base key is the one this port computes from the identity
    /// inputs (Rust twin: `the_base_key_is_computed_from_the_identity_inputs`).
    @Test("the fixture's base key is the whole-source qualification key this port computes")
    func baseKeyIsComputedFromTheIdentityInputs() throws {
        let f = try CrossPort.load()
        #expect(try f.computedBase() == f.base)
    }

    /// A receiver configured from the fixture's `qualified-workers.json`
    /// accepts Rust's receipts and fact result through its policy step
    /// (trusted profiles and the typed revision), the proof check and the
    /// commit, and then reads the result as this port's current typed result,
    /// its exclusions current against the base key this port computes. Before
    /// 2S21j the policy step refused it: the typed revisions differed. Rust
    /// twin: `a_configured_receiver_accepts_the_swift_fact_result`.
    @Test("a configured receiver accepts Rust's typed fact result end to end and counts it current")
    func configuredReceiverAcceptsRustFactResult() async throws {
        let f = try CrossPort.load()
        let configured = try CrossPort.receiverConfiguration().policies
        let envelopes = try CrossPort.decoded(f.rustProduced)
        let fact = try #require(envelopes.last)
        #expect(fact.workKey == Self.typedWorkKey(f.revision), "Rust files under this port's typed work key")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: DerivationStore.schemaDeclaration)
        let store = DerivationStore(storage: storage)
        let snapshot = DerivationSourceSnapshot(revision: f.revision, text: f.sourceText)
        for envelope in envelopes {
            try await store.stage(envelope)
            let policy = try #require(configured.policy(for: envelope), "the policy step admits \(envelope.workKey.taskID)")
            let preparation = try await store.prepare(resultID: envelope.resultID, source: snapshot, policy: policy)
            let prepared = try #require(preparation.prepared, "\(String(describing: preparation.reason))")
            if envelope.resultID == fact.resultID {
                #expect(try await GeniusLocusKit.validateQualificationProof(fact, rows: storage.rowStore, policies: configured,
                                                                 sourceUTF8ByteCount: f.sourceText.utf8.count) == .valid)
            }
            let disposition = try await storage.transaction(isolation: .serializable) { transaction in
                try await DerivationStore.commit(prepared, currentSource: snapshot, rowStore: transaction.rowStore)
            }
            #expect(disposition == .accepted)
        }
        let accepted = try #require(try await store.accepted(workKey: Self.typedWorkKey(f.revision)))
        #expect(accepted.resultID == fact.resultID)
        #expect(FactCoverageCounts.exclusionsCurrent(accepted, shapes: ["birthday", "work"], currentBase: try f.computedBase()))
    }
}
