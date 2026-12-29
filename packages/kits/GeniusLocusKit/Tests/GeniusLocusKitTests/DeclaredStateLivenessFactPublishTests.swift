// DeclaredStateLivenessFactPublishTests.swift
//
// Declared-state liveness sweep for spotlight-parse-defects-2, group G9: fact
// publication eligibility. `FactDerivationAdapter.publish` admits a fact-extraction
// source only when its state is in the fact-extraction set A16 = {0,1,2,3,16}. Every
// other raw in 0..<64 must not publish.
//
// Each raw gets one captured drawer whose `adjectiveBitmap` is then written with
// `rowStore.update`, the same single-column seed G1, G2, G3 and G12 use. The source is
// re-read with `getDrawer(id:)` before each publish, so the guard compares the stored
// state with the state the attempt staged from. The publish uses an empty fact list,
// as the duty tests do: eligibility is decided by the source row, not by the facts.
//
// Three outcomes are recorded per raw. `published` means publish returned a value
// (0 facts accepted). `refused` means it returned nil. `threw` means it raised an
// error; eligibility refusal at prepare time is a thrown outcome.
//
// Typed and untyped publication use public fact-source eligibility at prepare and
// typed state decoding in their commit callbacks. Prepare screens ineligible raws
// first, so these sweeps measure the composed paths, not isolated callback guards.

import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing

@_spi(Testing) @testable import GeniusLocusKit
@testable import LocusKit

@Suite("G9 fact publication eligibility state liveness", .serialized)
struct DeclaredStateSweepFactPublishTests {
    private let now = Date(timeIntervalSince1970: 1_800_000_000)

    /// What one publish attempt did for one raw.
    private enum Outcome: Equatable {
        case published
        case refused
        case threw(String)
    }

    private func openEstate(owner: String) async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let credentials = OwnerCredentials(ownerIdentifier: owner)
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await LocusKit.Estate.create(storage: storage, owner: credentials, now: now)
        let handle = try await kit.open(storage: storage, owner: credentials,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        try await kit.permitFactExtractionForTesting(for: handle, now: now)
        return (kit, handle)
    }

    private func spec() -> FactExtractorModelSpec {
        FactExtractorModelSpec(
            providerID: "test-provider", modelID: "nuextract-test",
            modelVersion: "q8", schemaVersion: "kgfact-extraction-v1",
            extractorKind: .specializedModel, maximumInputCharacters: 16_384,
            maximumFactsPerSource: 8)
    }

    /// One captured drawer per raw 0..<64, each with distinct content so capture does not
    /// deduplicate them. Returns the drawer id for each raw. Each drawer is filed through
    /// LocusKit's capture directly rather than the kit's verb: the verb adds the SSC-facts
    /// write and the wing-lexicon fold, which publication never reads (filing through
    /// LocusKit cut the two sweeps from about 35 s to 23 s on a loaded host).
    private func seed(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws -> [Int: String] {
        // GeniusLocusKit is an actor: its storage registry is read across the isolation boundary.
        let registered = await kit.storages[handle]
        let storage = try #require(registered)
        let estate = try await kit.estate(for: handle)
        var ids: [Int: String] = [:]
        for raw in 0..<64 {
            let drawer = try await estate.capture(CaptureFrame(
                content: "A friendly hello, marker \(raw).", channel: .typed, room: "facts",
                latticeAnchor: LatticeAnchor(udcCode: "000"), addedBy: "declared-state-sweep",
                embeddingModelID: "test-v1", eventTime: now), now: now.addingTimeInterval(TimeInterval(raw)))
            _ = try await storage.rowStore.update(
                table: "drawers",
                values: ["adjectiveBitmap": .bitmap(Int64(raw))],
                where: .eq(Column(table: "drawers", name: "id"), .text(drawer.id)))
            ids[raw] = drawer.id
        }
        return ids
    }

    /// Activates the empty extractor and returns what publish needs from the estate.
    private func publishContext(_ kit: GeniusLocusKit, _ handle: EstateHandle)
        async throws -> (recipeID: String, estateID: String, store: DrawerStore, derivations: DerivationStore) {
        let model = spec()
        let empty = ClosureFactExtractor(spec: model) { request in
            FactExtractionResponse(sourceDigest: request.sourceDigest, providerID: model.providerID,
                modelID: model.modelID, modelVersion: model.modelVersion, schemaVersion: model.schemaVersion,
                candidates: [])
        }
        _ = try await kit.activateFactExtractor(empty, recipeID: "declared-state-sweep", for: handle)
        let recipeID = try #require(await kit.factExtractorRecipeIDs[handle])
        let registered = await kit.storages[handle]
        let storage = try #require(registered)
        let store = try await DrawerStore(storage: storage, now: now)
        let derivations = DerivationStore(storage: storage)
        return (recipeID, handle.estateUUID.uuidString.lowercased(), store, derivations)
    }

    /// One publish attempt for the drawer with `id`, re-read so the guard sees its state.
    private func publish(_ id: String, _ context: (recipeID: String, estateID: String,
                                                   store: DrawerStore, derivations: DerivationStore), typed: Bool = false) async throws -> Outcome {
        let source = try #require(try await context.store.getDrawer(id: id))
        do {
            let count: Int?
            if typed {
                let progress = TypedFactProgress(coveredRanges: [SourceByteRange(start: 0, end: source.content.utf8.count)])
                count = try await FactDerivationAdapter.publishTyped(
                    estateID: context.estateID, source: source, recipeID: context.recipeID, spec: spec(),
                    library: nil, facts: [], progress: progress, store: context.store,
                    derivations: context.derivations, now: now)
            } else {
                count = try await FactDerivationAdapter.publish(
                    estateID: context.estateID, source: source, recipeID: context.recipeID, spec: spec(),
                    facts: [], store: context.store, derivations: context.derivations, now: now)
            }
            guard count != nil else { return .refused }
            return .published
        } catch {
            return .threw("\(error)")
        }
    }

    /// Precondition: a live source publishes. A failure here is a fixture problem, not a
    /// liveness result.
    @Test("G9 precondition: a live fact source publishes")
    func liveSourcePublishes() async throws {
        let (kit, handle) = try await openEstate(owner: "g9-precondition")
        let ids = try await seed(kit, handle)
        let context = try await publishContext(kit, handle)
        #expect(try await publish(try #require(ids[0]), context) == .published,
                "raw 0 is a live fact source and must publish")
    }

    /// Fact publication admits exactly A16 across 0..<64. Each raw's outcome is recorded,
    /// so a failure names the raws that published and the first refusal messages.
    // slow: per case, 64 captures and 64 publications on a shared estate (about 23 s for both cases on a loaded host).
    @Test("G9: typed and untyped fact publication admit exactly A16 across 0..<64",
          arguments: [false, true])
    func publicationAdmitsExactlyA16(typed: Bool) async throws {
        let (kit, handle) = try await openEstate(owner: "g9-sweep")
        let ids = try await seed(kit, handle)
        let context = try await publishContext(kit, handle)
        var outcomes: [Int: Outcome] = [:]
        for raw in 0..<64 {
            outcomes[raw] = try await publish(try #require(ids[raw]), context, typed: typed)
        }
        let admitted = Set(outcomes.filter { $0.value == .published }.map(\.key))
        let samples = outcomes.filter { $0.value != .published }.sorted { $0.key < $1.key }.prefix(3)
            .map { "raw \($0.key): \($0.value)" }
        #expect(admitted == DeclaredStateSweepContract.factExtractionSource,
                "\(DeclaredStateSweepContract.diff(admitted, DeclaredStateSweepContract.factExtractionSource)); first refusals: \(samples.joined(separator: " | "))")
    }
}
