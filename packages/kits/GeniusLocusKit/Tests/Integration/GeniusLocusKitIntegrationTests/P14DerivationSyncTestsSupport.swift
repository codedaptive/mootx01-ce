import CloudKit
import ConvergenceKit
import ConvergenceKitCloudKit
import FactExtractionKit
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LatticeLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport
@_spi(Testing) @testable import GeniusLocusKit

struct P14Fixture: Decodable {
    let estateID: String
    let sourceText: String
    let subject: String
    let predicate: String
    let normalizedValue: String
    let classifierText: String
    let currentCode: String
    let suggestedCode: String
    let deliveryOrders: [[String]]
    let factFamilies: [String]
    let localOnly: [String]
    static func load() throws -> Self {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Fixtures/adr032033/P14-artifact-sync.json")
        return try JSONDecoder().decode(Self.self, from: Data(contentsOf: url))
    }
}

extension P14DerivationSyncTests {
    struct Pair {
        let a: GeniusLocusKit
        let ah: EstateHandle
        let b: GeniusLocusKit
        let bh: EstateHandle
        let sa: InMemoryStorage
        let sb: InMemoryStorage
        let transport: TwoEstateFixture
        let source: Drawer
        let result: DerivationResult
        let rows: [String: [StorageRow]]
        let extractor: P14CanonicalExtractor
        let policies: DerivationReceiverPolicies
        let catalog: LatticeLabelCatalog
        let latticePolicy: LatticeScorePolicy
        /// Present only in the two observer-interleaving tests.
        let observerGate: ObserverDeliveryGate?
    }

    /// `delayedObserver` wraps A's raw storage in `DelayedObserverStorage`, so A's
    /// change notifications for every table but `derivation_results` arrive late.
    /// B is not delayed, so B's outbox entries land on their usual timing.
    func pair(classifier: Bool = false, qualifiedNegative: Bool = false, mixedResults: Bool = false,
                      failedHook: P14FailedHook? = nil, contestDuringInference: Bool = false,
                      acceptedSource: Bool = false, delayedObserver: Bool = false) async throws -> Pair {
        let f = try P14Fixture.load()
        let estateID = try #require(UUID(uuidString: f.estateID))
        let sa = InMemoryStorage(configuration: .init(estateID: estateID, backend: .inMemory))
        let sb = InMemoryStorage(configuration: .init(estateID: estateID, backend: .inMemory))
        let (a, ah) = try await open(sa, estateID: f.estateID)
        let (b, bh) = try await open(sb, estateID: f.estateID)
        let scratch = InMemoryStorage(configuration: .init(estateID: estateID, backend: .inMemory))
        let (s, sh) = try await open(scratch, estateID: f.estateID)
        let source = try await DrawerIDMint.withSequentialDrawerIDs {
            for burn in 1...9 {
                _ = try await s.capture(sh, CaptureFrame(content: "p14 burn \(burn)", channel: .typed, room: "p14-burn",
                    latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "p14-human", embeddingModelID: "p14-fixture"), now: now)
            }
            return try await a.capture(ah, CaptureFrame(content: qualifiedNegative
            ? "Hello there." : classifier ? f.classifierText : f.sourceText, channel: .typed, room: "p14-transfer",
            latticeAnchor: LatticeAnchor(udcCode: classifier ? f.currentCode : "004"), addedBy: "p14-human", embeddingModelID: "p14-fixture", eventTime: now), now: now) }
        let sourceID = source.id
        if acceptedSource {
            // An accepted source needs trust of canonical, derived or proposed (LocusKit S-1); facts filed from it
            // copy its whole adjective bitmap, so they are filed accepted.
            try await a.mutate(ah, MutateFrame(rowID: sourceID, kind: .correctTrust(.canonical)), now: now)
            try await a.mutate(ah, MutateFrame(rowID: sourceID, kind: .accept), now: now)
        }
        var contest: (@Sendable () async throws -> Void)? = nil
        if contestDuringInference {
            contest = { try await a.mutate(ah, MutateFrame(rowID: sourceID, kind: .contest), now: now) }
        }
        let extractor = P14CanonicalExtractor(rejectedReasons: mixedResults
            ? ["duplicate_model_candidate", "duplicate_model_candidate", "missing_required_verbatim_field"] : [],
            duringInference: contest)
        let catalog = LatticeLabelCatalog(catalogID: "p14-fdc-catalog", latticeDigest: String(repeating: "a", count: 64),
            language: "en", depth: 1, labels: [
                .init(code: "500", labelID: "fdc:500", descriptiveText: "Science", hierarchyPath: ["000", "500"]),
                .init(code: "600", labelID: "fdc:600", descriptiveText: "Technology", hierarchyPath: ["000", "600"])])
        let latticePolicy = LatticeScorePolicy(catalogID: catalog.catalogID, policyRevision: "filing-v1",
            qualityRanks: ["qualified-filing-en-v1": 1], minimumScoreByProfile: ["qualified-filing-en-v1": 0.85])
        if classifier {
            #expect(try await a.runLatticeScoreBatch(ah, scorer: P14FilingScorer(), catalog: catalog,
                policy: latticePolicy, now: now).scored == 1)
        } else {
            _ = try await a.activateFactExtractor(extractor, recipeID: "p14-canonical-duty", for: ah)
            if qualifiedNegative {
                try await a.activateFactQualifier(P14NegativeQualifier(), policy: .init(mode: .filter,
                    profileID: "p14-qualified-en-v1", qualifiedForFiltering: true, languages: ["en"],
                    positiveThreshold: 0.8, negativeThreshold: 0.2), languageHint: "en", for: ah)
            }
            let report = try await a.runFactExtractionBatch(ah, limit: 1, now: now)
            #expect(report.factsFiled == (qualifiedNegative ? 0 : 1))
        }
        let resultRows = try await rows(sa, "derivation_results")
        let envelopes = try resultRows.map { row -> DerivationResult in
            guard case let .blob(data)? = row["envelope"] else { throw P14FailedHook.Failure.interrupted }
            return try JSONDecoder().decode(DerivationResult.self, from: data)
        }
        // A fact result is the accepted one: a publication re-staged from the
        // guarded row (a state change during inference) leaves the first,
        // unaccepted envelope beside it.
        let accepted = classifier || qualifiedNegative ? nil : try await a.acceptedFactDerivation(ah, sourceID: source.id)
        let result = try accepted ?? #require(envelopes.first { $0.workKey.sourceRevision.sourceID == source.id &&
            $0.workKey.taskID == (qualifiedNegative ? "fact-qualification" : classifier ? "lattice-score" : "fact-extraction") })
        var snapshot: [String: [StorageRow]] = [:]
        for table in ["nodes", "drawers"] + Self.artifactTables { snapshot[table] = try await rows(sa, table) }
        let policies = DerivationReceiverPolicies(accepted: [acceptancePolicy(result)],
            lattice: classifier ? [.init(catalog: catalog, policy: latticePolicy)] : [])
        let hook: (@Sendable (AppliedBatch) async throws -> Void)?
        if let probe = failedHook { hook = { batch in try await probe.apply(batch) } }
        else { hook = nil }
        // The delay sits beneath SensitivityFilteredStorage, on the raw storage.
        // DerivationSyncStorage casts its base to SensitivityFilteredStorage, so a
        // wrapper between those two layers would break that cast.
        let observerGate = delayedObserver ? ObserverDeliveryGate() : nil
        let producerStorage: any Storage = observerGate.map { gate -> any Storage in
            DelayedObserverStorage(wrapping: sa, gate: gate)
        } ?? sa
        let instant = now
        let boundaryA = DerivationSyncStorage(wrapping: SensitivityFilteredStorage(wrapping: producerStorage, ceiling: .elevated,
                                                                                   now: { instant }),
                                              sourceAccess: { _, _ in true })
        let boundaryB = DerivationSyncStorage(wrapping: SensitivityFilteredStorage(wrapping: sb, ceiling: .elevated, now: { instant }),
                                              sourceAccess: { _, _ in true })
        var manifestA = manifest(), manifestB = manifest(hook: hook)
        manifestA.outboundAuthorizer = boundaryA; manifestB.outboundAuthorizer = boundaryB
        let transport = TwoEstateFixture(storageA: boundaryA, storageB: boundaryB, cloud: CloudZoneFake(),
            manifestA: manifestA, manifestB: manifestB)
        try await transport.setUp()
        // setUp() enables both engines, and each enable() builds a background drain.
        // Detach both before any write, so the explicit push and pull in send() are
        // the only transport.
        let engineA = await transport.engineA
        let engineB = await transport.engineB
        await detachBackgroundDrain(engineA)
        await detachBackgroundDrain(engineB)
        return .init(a: a, ah: ah, b: b, bh: bh, sa: sa, sb: sb, transport: transport,
            source: source, result: result, rows: snapshot, extractor: extractor, policies: policies,
            catalog: catalog, latticePolicy: latticePolicy, observerGate: observerGate)
    }
}
