import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
@_spi(Testing) @testable import GeniusLocusKit

/// The receiver's row check (`validateReceivedFactRows`) compares a received
/// fact with the stored row as UTF-8 bytes. A fact whose subject or search projection is the stored
/// one spelled NFD agrees under `String ==` and is refused here, as Rust
/// `received_fact_rows` refuses it.
@Suite("Received fact rows compare as UTF-8 bytes", .serialized)
struct ReceivedFactRowsByteComparisonTests {
    /// A stored fact row with no readable adjective never agrees with its
    /// artifact, as Rust `received_fact_rows` refuses it.
    @Test("a stored row with no readable adjective is refused")
    func aStoredRowWithNoReadableAdjectiveIsRefused() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let fact = KGFact(subject: "s", predicate: "p", object: "o", sourceDrawerID: "", adjectiveBitmap: 0,
                          filedAt: Date(timeIntervalSince1970: 1_790_000_000))
        for value: TypedValue? in [nil, .null, .text("0")] {
            var values: [String: TypedValue] = [:]
            if let value { values["adjectiveBitmap"] = value }
            #expect(try await !GeniusLocusKit.receivedAdjectiveAgrees(StorageRow(values: values), fact,
                                                                   rowStore: storage.rowStore))
        }
        #expect(try await GeniusLocusKit.receivedAdjectiveAgrees(StorageRow(values: ["adjectiveBitmap": .bitmap(0)]), fact,
                                                                rowStore: storage.rowStore), "a readable equal adjective agrees")
    }

    private let now = Date(timeIntervalSince1970: 1_700_000_000)
    private static let nfc = "Jos\u{E9}", nfd = "Jose\u{301}"
    private static let quote = "Jos\u{E9}'s birthday is June 20th."

    @Test("an NFD subject or projection does not agree with the NFC stored row")
    func nfdDoesNotAgree() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "2s21g-rows")
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        try await kit.permitFactExtractionForTesting(for: handle, now: now)
        let source = try await kit.capture(handle, CaptureFrame(content: Self.quote, channel: .typed, room: "rows",
            latticeAnchor: LatticeAnchor(udcCode: "000"), addedBy: "2s21g-test", embeddingModelID: "test-v1", eventTime: now), now: now)
        let spec = FactExtractorModelSpec(providerID: "rows-provider", modelID: "rows", modelVersion: "1",
            schemaVersion: "kgfact-extraction-v1", extractorKind: .specializedModel, maximumInputCharacters: 16_384,
            maximumFactsPerSource: 8)
        let extractor = ClosureFactExtractor(spec: spec) { request in
            FactExtractionResponse(sourceDigest: request.sourceDigest, providerID: spec.providerID, modelID: spec.modelID,
                modelVersion: spec.modelVersion, schemaVersion: spec.schemaVersion,
                candidates: [FactCandidate(subject: Self.nfc, predicate: "birthday", object: "June 20th",
                    evidenceQuote: Self.quote, confidence: 0.9)])
        }
        _ = try await kit.activateFactExtractor(extractor, recipeID: "rows-recipe", for: handle)
        #expect(try await kit.runFactExtractionBatch(handle, now: now).completedSources == 1)
        let accepted = try #require(try await kit.acceptedFactDerivation(handle, sourceID: source.id))
        let facts = try await kit.estate(for: handle).allKGFacts().filter { $0.sourceDrawerID == source.id }
        #expect(facts.count == 1 && facts.first?.subject == Self.nfc)
        let text = String(decoding: try FactDerivationAdapter.factArtifactData(facts), as: UTF8.self)
        func valid(_ artifact: String) async throws -> Bool {
            try await GeniusLocusKit.validateReceivedFactRows(accepted, artifacts: ["facts-v1": Data(artifact.utf8)],
                rowStore: storage.rowStore)
        }
        #expect(try await valid(text))
        let subject = "\"subject\":\"\(Self.nfc)\""
        #expect(text.components(separatedBy: subject).count == 2)
        #expect(try await !valid(text.replacingOccurrences(of: subject, with: "\"subject\":\"\(Self.nfd)\"")))
        let projection = try #require(facts.first?.searchProjection)
        #expect(projection.contains(Self.nfc))
        let projected = "\"searchProjection\":\"\(projection)\""
        #expect(text.components(separatedBy: projected).count == 2)
        let nfdProjection = projection.replacingOccurrences(of: Self.nfc, with: Self.nfd)
        #expect(projection == nfdProjection)
        #expect(try await !valid(text.replacingOccurrences(of: projected, with: "\"searchProjection\":\"\(nfdProjection)\"")))
    }

    /// Why the receiver's two predicate checks (`predicate_id` against
    /// `predicate`, and the shape's predicate list) cannot be split by any
    /// input today: every catalog predicate is ASCII and holds none of the
    /// three scalars an ASCII string is canonically equivalent to (`K`, `;`,
    /// the grave accent), so `String ==` and bytes agree on them. The checks
    /// compare bytes anyway (`ReceivedText`), so a future catalog entry cannot
    /// reopen the split.
    @Test("every catalog predicate is ASCII with no confusable scalar")
    func catalogPredicatesCannotSplit() {
        for shape in FactShapeCatalog.shapes {
            for predicate in shape.predicates {
                #expect(predicate.utf8.allSatisfy { $0 < 0x80 } && !predicate.contains(where: { "K;`".contains($0) }),
                        "\(predicate)")
            }
        }
    }
}
