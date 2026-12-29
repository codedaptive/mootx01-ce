// DeclaredStateLivenessQualificationTests.swift
//
// Declared-state liveness sweep for spotlight-parse-defects-2, group G11: fact
// qualification source eligibility. `FactQualificationDerivation` files a qualification
// receipt for a source only when the source is a fact-extraction source. The contract
// set is A16 = {0,1,2,3,16}. Every other raw in 0..<64 must file nothing.
//
// Two observables, both through `publishNegative`. Its `publish` helper (private) runs
// the prepare step on the source the caller passed, then commits inside a serializable
// transaction that re-reads the stored row.
//
//   * Fresh source (public path). The source is read from the estate after its state is
//     written, so prepare sees the stored state. Prepare refuses every raw outside A16
//     (`Drawer.isFactExtractionSource`, LocusKit/Drawer+FactExtractionSource.swift).
//   * Moved source (the race the serializable transaction exists for). The source is
//     captured at the active state, then its state is written, then it is published with
//     the captured value. Prepare and `DerivationStore.commit` both judge that captured
//     snapshot. The SQL adjective equality pin requires the stored row to agree with
//     that snapshot; every state change is stale, even between two eligible states.
//
// Seeding. Each source is captured by the production `capture` verb, then the raw under
// test is written into its `adjectiveBitmap` with `rowStore.update`.

import FactExtractionKit
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing

@testable import GeniusLocusKit

/// A qualifier that is never asked to qualify: `publishNegative` takes a finished result,
/// so the identity fields are the only ones it reads.
private struct StateSweepQualifier: FactQualifier {
    let packageID = String(repeating: "b", count: 64)
    let providerRecipeID = "declared-state-classifier-v1"
    let taskRecipeID = "fact-qualification-shapes-v1"

    func qualify(_ request: FactQualificationRequest) async throws -> FactQualificationResult {
        throw FactExtractionError.inferenceFailed("declared-state sweep: publishNegative takes a finished result")
    }
}

@Suite("G11 fact qualification source state liveness", .serialized)
struct DeclaredStateSweepQualificationTests {
    private let now = Date(timeIntervalSince1970: 1_700_000_000)

    /// What one publish attempt did for one raw.
    private enum Outcome: Equatable {
        case accepted
        case returned(String)
        case threw(String)
    }

    private func policy() -> FactQualificationPolicy {
        FactQualificationPolicy(mode: .filter, profileID: "declared-state-en-v1", qualifiedForFiltering: true,
            languages: ["en"], positiveThreshold: 0.8, negativeThreshold: 0.2)
    }

    private func open() async throws -> (GeniusLocusKit, EstateHandle, InMemoryStorage) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let credentials = OwnerCredentials(ownerIdentifier: "declared-state-qualification")
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await LocusKit.Estate.create(storage: storage, owner: credentials, now: now)
        let handle = try await kit.open(storage: storage, owner: credentials,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        return (kit, handle, storage)
    }

    /// One captured source. `label` and `raw` keep each source's content, and so its work
    /// key, distinct. The source is filed through LocusKit's capture directly rather than
    /// the kit's verb: the verb adds the SSC-facts write and the wing-lexicon fold, which
    /// the commit gate never reads (filing through LocusKit cut the fresh-source sweep
    /// from about 26 s to 18 s on a loaded host).
    private func capture(_ kit: GeniusLocusKit, _ handle: EstateHandle, label: String, raw: Int) async throws -> Drawer {
        try await kit.estate(for: handle).capture(CaptureFrame(
            content: "Jacke's birthday is June 20. \(label) marker \(raw) closes this row.",
            channel: .typed, room: "declared-state-qualification",
            latticeAnchor: LatticeAnchor(udcCode: "000"), addedBy: "declared-state-sweep",
            embeddingModelID: "test-v1", eventTime: now), now: now.addingTimeInterval(TimeInterval(raw)))
    }

    /// Writes `raw` into the stored source row's adjectiveBitmap.
    private func setState(_ storage: InMemoryStorage, _ drawer: Drawer, raw: Int) async throws {
        _ = try await storage.rowStore.update(
            table: "drawers", values: ["adjectiveBitmap": .bitmap(Int64(raw))],
            where: .eq(Column(table: "drawers", name: "id"), .text(drawer.id)))
    }

    /// One whole-source publish of `source` as the caller holds it. Accepted means the
    /// receipt was committed; anything else is what the path returned or threw.
    private func publish(_ source: Drawer, estateID: String, storage: InMemoryStorage) async throws -> Outcome {
        let qualifier = StateSweepQualifier()
        let end = source.content.utf8.count
        let result = FactQualificationResult(inputIdentity: "declared-state-sweep",
            packageID: qualifier.packageID, providerRecipeID: qualifier.providerRecipeID,
            catalogID: FactShapeCatalog.catalogID, catalogVersion: FactShapeCatalog.version,
            catalogDigest: FactShapeCatalog.digest, scores: [],
            coveredSpans: [FactSourceSpan(start: 0, end: end, startUTF8Byte: 0, endUTF8Byte: end)],
            truncated: false)
        do {
            let disposition = try await FactQualificationDerivation.publishNegative(estateID: estateID,
                source: source, qualifier: qualifier, policy: policy(), result: result,
                languageHint: "en", storage: storage, now: now)
            return disposition == .accepted ? .accepted : .returned(disposition.rawValue)
        } catch {
            return .threw("\(error)")
        }
    }

    /// Precondition: a live source's whole-source negative is accepted. A failure here is
    /// a fixture problem, not a liveness result.
    @Test("G11 precondition: a live source's whole-source negative is accepted")
    func liveSourceIsAccepted() async throws {
        let (kit, handle, storage) = try await open()
        let drawer = try await capture(kit, handle, label: "precondition", raw: 0)
        try #require(drawer.isFactExtractionSource, "the captured source is a fact-extraction source")
        let outcome = try await publish(drawer, estateID: handle.estateUUID.uuidString.lowercased(), storage: storage)
        #expect(outcome == .accepted, "raw 0 is a live fact source and must be published")
    }

    /// Fresh-source sweep: the source is read after its state is written, so prepare and
    /// the stored row agree. Prepare refuses every raw outside A16.
    // slow: 64 states, each one capture, one re-read and one publication on a shared estate (about 18 s on a loaded host).
    @Test("G11: a fresh source is published for exactly A16 across 0..<64")
    func freshSourcePublishesExactlyA16() async throws {
        let (kit, handle, storage) = try await open()
        let estateID = handle.estateUUID.uuidString.lowercased()
        var outcomes: [Int: Outcome] = [:]
        for raw in 0..<64 {
            let captured = try await capture(kit, handle, label: "fresh", raw: raw)
            try await setState(storage, captured, raw: raw)
            let fresh = try #require(try await kit.estate(for: handle).getDrawers(ids: [captured.id]).first)
            outcomes[raw] = try await publish(fresh, estateID: estateID, storage: storage)
        }
        let admitted = Set(outcomes.filter { $0.value == .accepted }.map(\.key))
        let samples = outcomes.filter { $0.value != .accepted }.sorted { $0.key < $1.key }.prefix(3)
            .map { "raw \($0.key): \($0.value)" }
        let expected = DeclaredStateSweepContract.factExtractionSource
        #expect(admitted == expected,
                "\(DeclaredStateSweepContract.diff(admitted, expected)); first refusals: \(samples.joined(separator: " | "))")
    }

    /// The SQL equality pin refuses any adjective change after inference,
    /// including changes between two eligible states. Only the unchanged raw
    /// can publish; the fresh-source sweep above proves the A16 state set.
    // slow: 64 states, each one capture and one publication on a shared estate (about 5 s on a loaded host).
    @Test("G11: the adjective equality pin refuses every changed state across 0..<64")
    func movedSourceRequiresUnchangedAdjective() async throws {
        let (kit, handle, storage) = try await open()
        let estateID = handle.estateUUID.uuidString.lowercased()
        var outcomes: [Int: Outcome] = [:]
        var expected = Set<Int>()
        for raw in 0..<64 {
            let inferred = try await capture(kit, handle, label: "moved", raw: raw)
            try #require(inferred.isFactExtractionSource, "raw \(raw): the inferred snapshot is eligible")
            if raw == Int(inferred.adjectiveBitmap & 63) { expected.insert(raw) }
            try await setState(storage, inferred, raw: raw)
            outcomes[raw] = try await publish(inferred, estateID: estateID, storage: storage)
        }
        let admitted = Set(outcomes.filter { $0.value == .accepted }.map(\.key))
        let samples = outcomes.filter { $0.value != .accepted }.sorted { $0.key < $1.key }.prefix(3)
            .map { "raw \($0.key): \($0.value)" }
        #expect(admitted == expected,
                "\(DeclaredStateSweepContract.diff(admitted, expected)); first refusals: \(samples.joined(separator: " | "))")
    }
    @Test("4a: a provenance-only source race is stale")
    func g11ProvenanceOnlyChangeIsStale() async throws {
        let (kit, handle, storage) = try await open()
        let inferred = try await capture(kit, handle, label: "provenance-only", raw: 0)
        try #require(inferred.isFactExtractionSource)
        _ = try await storage.rowStore.update(table: "drawers",
            values: ["provenance": .bitmap(inferred.provenance ^ 1)],
            where: .eq(Column(table: "drawers", name: "id"), .text(inferred.id)))
        let outcome = try await publish(inferred, estateID: handle.estateUUID.uuidString.lowercased(), storage: storage)
        #expect(outcome == .returned("stale"), "provenance alone changed after inference; expected stale, got \(outcome)")
    }

}
