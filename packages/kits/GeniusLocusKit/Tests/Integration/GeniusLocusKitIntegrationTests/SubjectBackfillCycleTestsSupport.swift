import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@_spi(Testing) @testable import GeniusLocusKit

// Shared setup for the SubjectBackfillCycleTests suite: the capture instant, the estate opener,
// the subject-debt seeder, and the stub, tiered, refusing, unavailable, inadmissible and
// over-length subject producers the test pieces register.

extension SubjectBackfillCycleTests {
    static let captureNow = Date(timeIntervalSince1970: 1_699_000_000)

    func openEstate(
        owner: String
    ) async throws -> (GeniusLocusKit, EstateHandle, LocusKit.Estate) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        let creds = OwnerCredentials(ownerIdentifier: owner)
        _ = try await LocusKit.Estate.create(storage: storage, owner: creds, now: Self.captureNow)
        let handle = try await kit.open(
            storage: storage, owner: creds,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.captureNow)
        let estate = try await kit.estate(for: handle)
        return (kit, handle, estate)
    }

    func seedDebt(
        _ kit: GeniusLocusKit, _ handle: EstateHandle, count: Int
    ) async throws {
        for i in 1...count {
            let frame = CaptureFrame(
                content: "Debt row number \(i) awaiting a subject.",
                channel: .typed,
                room: "backfill-tests",
                latticeAnchor: LatticeAnchor(udcCode: "000"),
                addedBy: "subject-backfill-tests",
                embeddingModelID: "test-model-v1")
            _ = try await kit.capture(handle, frame, now: Self.captureNow.addingTimeInterval(TimeInterval(i)))
        }
    }
}

/// Deterministic stub producer: derives a valid register subject from
/// the content's first line.
struct StubProducer: SubjectProducer {
    let pipelineVersion = "stub-v1"
    func subject(forContent content: String) async throws -> String {
        String(content.split(separator: "\n").first.map(String.init)!.prefix(120))
    }
}

/// Producer with regeneration tiers — regenerates the
/// deterministic tiers, never ai-v1.
struct TieredStubProducer: SubjectProducer {
    let pipelineVersion = "tiered-stub-v1"
    let regeneratesPipelines = ["consolidation-v1", "seed-v1"]
    func subject(forContent content: String) async throws -> String {
        String(content.split(separator: "\n").first.map(String.init)!.prefix(120))
    }
}

/// Producer whose output always violates the register (narrative frame)
/// — proves inadmissible output settles the drawer without storing a subject.
struct InadmissibleProducer: SubjectProducer {
    let pipelineVersion = "bad-v1"
    func subject(forContent content: String) async throws -> String {
        "This is a summary that violates the register."
    }
}

/// Refuses any content carrying the marker word, produces for the rest.
struct RefusingProducer: SubjectProducer {
    let pipelineVersion = "refusing-v1"
    func subject(forContent content: String) async throws -> String {
        if content.contains("REFUSE") { throw SubjectProducerError.refused(reason: "guardrail") }
        return String(content.split(separator: "\n").first.map(String.init)!.prefix(120))
    }
}

/// Cannot answer at all right now.
struct UnavailableProducer: SubjectProducer {
    let pipelineVersion = "unavailable-v1"
    func subject(forContent content: String) async throws -> String {
        throw SubjectProducerError.unavailable(reason: "rate limited")
    }
}

/// Answers over the 120-character contract, the shapes the on-device model
/// returns for dense technical drawers. Twin of Rust `OverLengthProducer`.
struct OverLengthProducer: SubjectProducer {
    let pipelineVersion = "over-length-v1"
    /// 40 four-character words ("w01 " … "w40"): 159 characters.
    static let words = (1...40).map { String(format: "w%02d", $0) }.joined(separator: " ")
    func subject(forContent content: String) async throws -> String {
        if content.hasPrefix("words") { return Self.words }
        if content.hasPrefix("identifier") { return String(repeating: "x", count: 150) }
        // 130 two-scalar grapheme clusters (e + combining acute), no space.
        return String(repeating: "e\u{301}", count: 130)
    }
}
