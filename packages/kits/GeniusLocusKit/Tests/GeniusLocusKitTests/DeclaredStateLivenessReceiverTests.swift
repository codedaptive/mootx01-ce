// DeclaredStateLivenessReceiverTests.swift
//
// Declared-state liveness sweeps for spotlight-parse-defects-2, groups G7 and G8: the
// derivation receiver's two state reads on an arriving fact result.
//
//   G7 row agreement (`validateReceivedFactRows`). The contract cell is the refresh
//      gate admits a stored row whose marker and binding name another result only
//      in typed Cluster A {0,1,2,3}. Raw 18 agrees before that gate through the
//      withdrawn-machine-row skip, so the observed refresh set is A plus 18.
//      Same-result artifact agreement has no liveness gate in either port.
//   G8 source eligibility (`receiverSnapshot`, reached through `acceptTransferredDerivation`).
//      Contract set: eligible = A16 for the fact task, and eligible = Cluster A for the
//      lattice task, which takes `LatticeSuggestionAdapter.eligible`.
//
// Fixture. One drawer is captured as a fact-extraction source at raw 0 (live), extracted
// by a closure extractor with one candidate, and accepted. The accepted result and its
// stored fact row are the receiver's inputs.
//
// G7 writes the raw under test into the stored fact row and into the `facts-v1` artifact
// as the same value. `receivedAdjectiveAgrees` then agrees by equality, so the state gate
// is the only variable. The artifact is edited through JSONSerialization, a real parser,
// not by regex. The sweep uses the refresh path: the marker and binding name
// another result, isolating the refresh branch's state gate.
//
// G8 observes the disposition. `.retained` is what acceptance returns for a result already
// accepted for its work key, and it is returned only after the snapshot's eligibility and
// revision checks pass (`acceptReceived` in Derivations/GeniusLocusKit+acceptReceived.swift). An ineligible raw returns
// `.refused` before that. The fixture's result is already accepted, so the sweep never writes
// a new acceptance.
//
// This file holds the fixtures and the G7 suite. The G8 suite is in
// DeclaredStateSweepReceiverSnapshotTests.swift; the 4b twins, which share these fixtures,
// are in ReceiverProducerAuthorizationTests.swift.

import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LatticeLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing

@_spi(Testing) @testable import GeniusLocusKit
@testable import LocusKit

/// One fact-extraction source with its accepted fact result, on its own estate.
struct AcceptedFactFixture {
    let kit: GeniusLocusKit
    let handle: EstateHandle
    let storage: InMemoryStorage
    let sourceID: String
    let accepted: DerivationResult
    let factID: String
    /// The `facts-v1` bytes the publisher produced for the one fact.
    let artifact: Data
}

enum AcceptedFactFixtureBuilder {
    static let now = Date(timeIntervalSince1970: 1_700_000_000)
    static let quote = "Jacke's birthday is June 20th."
    /// Result id that names a result other than the accepted one. A row carrying it is the
    /// refresh awaiting this device (see `markOtherResult`).
    static let otherResultID = "declared-state-other-result"

    static func make(_ name: String) async throws -> AcceptedFactFixture {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "declared-state-\(name)")
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.now)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.now)
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        try await kit.permitFactExtractionForTesting(for: handle, now: now)
        let source = try await kit.capture(handle, CaptureFrame(content: quote, channel: .typed, room: "receiver-sweep",
            latticeAnchor: LatticeAnchor(udcCode: "000"), addedBy: "declared-state-sweep",
            embeddingModelID: "test-v1", eventTime: now), now: now)
        let spec = FactExtractorModelSpec(providerID: "declared-state-provider", modelID: "declared-state",
            modelVersion: "1", schemaVersion: "kgfact-extraction-v1", extractorKind: .specializedModel,
            maximumInputCharacters: 16_384, maximumFactsPerSource: 8)
        let extractor = ClosureFactExtractor(spec: spec) { request in
            FactExtractionResponse(sourceDigest: request.sourceDigest, providerID: spec.providerID,
                modelID: spec.modelID, modelVersion: spec.modelVersion, schemaVersion: spec.schemaVersion,
                candidates: [FactCandidate(subject: "Jacke", predicate: "birthday", object: "June 20th",
                    evidenceQuote: quote, confidence: 0.9)])
        }
        _ = try await kit.activateFactExtractor(extractor, recipeID: "declared-state-recipe", for: handle)
        let run = try await kit.runFactExtractionBatch(handle, now: now)
        try #require(run.completedSources == 1, "the one source is extracted")
        let accepted = try #require(try await kit.acceptedFactDerivation(handle, sourceID: source.id),
            "the extracted fact result is accepted for the source")
        let facts = try await kit.estate(for: handle).allKGFacts().filter { $0.sourceDrawerID == source.id }
        try #require(facts.count == 1, "one fact is filed for the source")
        return AcceptedFactFixture(kit: kit, handle: handle, storage: storage, sourceID: source.id,
            accepted: accepted, factID: facts[0].id, artifact: try FactDerivationAdapter.factArtifactData(facts))
    }

    /// The artifact with every fact's `adjectiveBitmap` set to `raw`. The artifact is a
    /// JSON array of fact objects. Only that one key is rewritten; every other field is
    /// carried over as the parser read it.
    static func rewritten(_ base: Data, adjectiveBitmap raw: Int64) throws -> Data {
        guard var objects = try JSONSerialization.jsonObject(with: base) as? [[String: Any]] else {
            throw AcceptedFactFixtureError.artifactShape
        }
        for index in objects.indices { objects[index]["adjectiveBitmap"] = NSNumber(value: raw) }
        return try JSONSerialization.data(withJSONObject: objects, options: [.sortedKeys])
    }

    /// Writes `raw` into the stored fact row's adjectiveBitmap.
    static func setFactState(_ fixture: AcceptedFactFixture, raw: Int64) async throws {
        _ = try await fixture.storage.rowStore.update(
            table: "kg_facts", values: ["adjectiveBitmap": .bitmap(raw)],
            where: .eq(Column(table: "kg_facts", name: "id"), .text(fixture.factID)))
    }

    /// Points the stored fact row and its binding at `otherResultID`, the state of a row
    /// whose refresh awaits this device. The binding's work-key digest is left as it was,
    /// so the refresh branch's work-key check still passes.
    static func markOtherResult(_ fixture: AcceptedFactFixture) async throws {
        _ = try await fixture.storage.rowStore.update(
            table: "kg_facts", values: ["derivation_result_id": .text(otherResultID)],
            where: .eq(Column(table: "kg_facts", name: "id"), .text(fixture.factID)))
        _ = try await fixture.storage.rowStore.update(
            table: "fact_derivation_bindings", values: ["result_id": .text(otherResultID)],
            where: .eq(Column(table: "fact_derivation_bindings", name: "id"), .text(fixture.factID)))
    }

    /// Runs the receiver row check for every raw in 0..<64 and returns the raws it agrees
    /// with. Each raw sets the stored row and the artifact to the same state, so the
    /// adjective comparison agrees by equality. A throw is recorded, not rethrown, so the
    /// rest of the sweep still runs and the failure names the raw.
    static func agreeingRaws(_ fixture: AcceptedFactFixture) async throws -> (agree: Set<Int>, threw: [Int: String]) {
        var agree = Set<Int>()
        var threw: [Int: String] = [:]
        for raw in 0..<64 {
            try await setFactState(fixture, raw: Int64(raw))
            let data = try rewritten(fixture.artifact, adjectiveBitmap: Int64(raw))
            do {
                let agrees = try await GeniusLocusKit.validateReceivedFactRows(fixture.accepted,
                    artifacts: ["facts-v1": data], rowStore: fixture.storage.rowStore)
                if agrees { agree.insert(raw) }
            } catch {
                threw[raw] = "\(error)"
            }
        }
        return (agree, threw)
    }
}

private enum AcceptedFactFixtureError: Error {
    case artifactShape
}

// MARK: - G7: receiver row agreement

@Suite("G7 receiver fact-row agreement state liveness", .serialized)
struct DeclaredStateSweepReceiverRowTests {
    /// Cluster A from the refresh gate, plus raw 18 from the withdrawn skip that runs first.
    private static var refreshExpected: Set<Int> { DeclaredStateSweepContract.clusterA.union([18]) }

    /// Precondition: a live row whose marker names another result agrees with its artifact.
    /// A failure here is a fixture problem, not a liveness result. It also shows the
    /// artifact round trip through JSONSerialization keeps the fact's filedAt exact.
    @Test("G7 precondition: a live row whose marker names another result agrees")
    func liveOtherResultRowAgrees() async throws {
        let fixture = try await AcceptedFactFixtureBuilder.make("g7-precondition")
        try await AcceptedFactFixtureBuilder.markOtherResult(fixture)
        try await AcceptedFactFixtureBuilder.setFactState(fixture, raw: 0)
        let data = try AcceptedFactFixtureBuilder.rewritten(fixture.artifact, adjectiveBitmap: 0)
        let agrees = try await GeniusLocusKit.validateReceivedFactRows(fixture.accepted,
            artifacts: ["facts-v1": data], rowStore: fixture.storage.rowStore)
        #expect(agrees, "raw 0 is a live refresh row and must agree")
    }

    /// The refresh branch agrees with exactly typed Cluster A plus raw 18 through
    /// the withdrawn-machine-row skip.
    @Test("G7: the refresh branch agrees with exactly cluster A plus the withdrawn row across 0..<64")
    func refreshBranchAgreesExactlyClusterA() async throws {
        let fixture = try await AcceptedFactFixtureBuilder.make("g7-refresh")
        try await AcceptedFactFixtureBuilder.markOtherResult(fixture)
        let (agree, threw) = try await AcceptedFactFixtureBuilder.agreeingRaws(fixture)
        #expect(agree == Self.refreshExpected,
                "\(DeclaredStateSweepContract.diff(agree, Self.refreshExpected)); threw for \(threw.count) raws")
    }

    // The same-result branch compares artifact identity and access, not state
    // liveness, in both ports. The refresh-only state contract is tested above.
}

// MARK: - G8 lattice fixture

/// A scored lattice result for one drawer, accepted on its own estate. The receiver reads the
/// drawer's raw through `LatticeSuggestionAdapter.sourceSnapshot`, the lattice task's snapshot.
struct AcceptedLatticeFixture {
    let kit: GeniusLocusKit
    let handle: EstateHandle
    let storage: InMemoryStorage
    let sourceID: String
    let accepted: DerivationResult
    /// The acceptance policy that admits the fixture's lattice result under its own task.
    let acceptancePolicy: DerivationAcceptancePolicy
    /// The lattice receiver profile the receiver needs to validate the scored artifact.
    let receiverProfile: LatticeReceiverProfile
}

/// The scripted filing scorer for the lattice fixture. Its scores clear the policy's 0.85
/// threshold for the scored label, so the scored result is accepted.
private struct DeclaredStateFilingScorer: LatticeScorer {
    let packageID = "declared-state-classifier-package"
    let providerRecipeID = "declared-state-filing-recipe-v1"
    let policyProfileID = "qualified-filing-en-v1"
    let supportedLanguages: Set<String> = ["en"]
    let labelLimit = 14
    let inputLimit = 4_096
    func score(request: LatticeScoreRequest) async throws -> LatticeScoreResult {
        LatticeScoreResult.validate(request: request, packageID: packageID,
            providerRecipeID: providerRecipeID, policyProfileID: policyProfileID,
            scores: [.init(code: "600", rawScore: 0.91, scoreKind: .sigmoid),
                .init(code: "500", rawScore: 0.12, scoreKind: .sigmoid)],
            coveredLabelIDs: request.catalog.labels.map(\.labelID), inputTruncated: false)
    }
}

enum AcceptedLatticeFixtureBuilder {
    static let now = Date(timeIntervalSince1970: 1_700_000_000)

    static func make(_ name: String) async throws -> AcceptedLatticeFixture {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "declared-state-\(name)")
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.now)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.now)
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        try await kit.permitFactExtractionForTesting(for: handle, now: now)
        let catalog = LatticeLabelCatalog(catalogID: "declared-state-fdc-catalog",
            latticeDigest: String(repeating: "a", count: 64), language: "en", depth: 1,
            labels: [.init(code: "500", labelID: "fdc:500", descriptiveText: "Science", hierarchyPath: ["000", "500"]),
                .init(code: "600", labelID: "fdc:600", descriptiveText: "Technology", hierarchyPath: ["000", "600"])])
        let policy = LatticeScorePolicy(catalogID: catalog.catalogID, policyRevision: "filing-v1",
            qualityRanks: ["qualified-filing-en-v1": 1], minimumScoreByProfile: ["qualified-filing-en-v1": 0.85])
        let source = try await kit.capture(handle, CaptureFrame(content: "A circuit analysis note.", channel: .typed,
            room: "receiver-sweep", latticeAnchor: LatticeAnchor(udcCode: "500"), addedBy: "declared-state-sweep",
            embeddingModelID: "test-v1", eventTime: now), now: now)
        let report = try await kit.runLatticeScoreBatch(handle, scorer: DeclaredStateFilingScorer(),
            catalog: catalog, policy: policy, now: now)
        try #require(report.scored == 1, "the one source is scored")
        let revision = LatticeSuggestionAdapter.sourceRevision(estateID: handle.estateUUID.uuidString.lowercased(), source: source)
        let work = LatticeSuggestionAdapter.workKey(sourceRevision: revision, policy: policy)
        let accepted = try await DerivationStore(storage: storage).accepted(workKey: work)
        let result = try #require(accepted, "the scored lattice result is accepted for the source")
        return AcceptedLatticeFixture(kit: kit, handle: handle, storage: storage, sourceID: source.id, accepted: result,
            acceptancePolicy: .init(taskID: result.workKey.taskID, semanticRecipeID: result.workKey.semanticRecipeID,
                catalogID: result.workKey.catalogID, targetPolicyRevision: result.workKey.targetPolicyRevision,
                qualityRanks: [result.qualityProfileID: 1]),
            receiverProfile: .init(catalog: catalog, policy: policy))
    }
}
