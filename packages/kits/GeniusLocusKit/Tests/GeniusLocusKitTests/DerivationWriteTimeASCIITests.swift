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

/// A scorer and a qualifier whose package id is not ASCII; never asked to
/// work, because activation refuses them.
private struct NonASCIIScorer: LatticeScorer {
    let packageID = "classifieur-\u{E9}"
    let providerRecipeID = "filing-recipe-v1"
    let policyProfileID = "qualified-filing-en-v1"
    let supportedLanguages: Set<String> = ["en"]
    let labelLimit = 14
    let inputLimit = 4_096
    func score(request: LatticeScoreRequest) async throws -> LatticeScoreResult { throw CancellationError() }
}
private struct NonASCIIQualifier: FactQualifier {
    let executionIdentity: String? = nil
    let packageID = "qualifieur-\u{E9}"
    let providerRecipeID = "qualifier-recipe"
    let taskRecipeID = "qualifier-task"
    func qualify(_ request: FactQualificationRequest) async throws -> FactQualificationResult { throw CancellationError() }
}

/// A scorer and a qualifier with the given envelope ids, never asked to work.
private struct IDScorer: LatticeScorer {
    var packageID = "shared-classifier-package"
    var providerRecipeID = "filing-recipe-v1"
    var policyProfileID = "qualified-filing-en-v1"
    let supportedLanguages: Set<String> = ["en"]
    let labelLimit = 14
    let inputLimit = 4_096
    func score(request: LatticeScoreRequest) async throws -> LatticeScoreResult { throw CancellationError() }
}
private struct IDQualifier: FactQualifier {
    let executionIdentity: String? = nil
    let packageID = "classifier-package"
    var providerRecipeID = "classifier-v1"
    let taskRecipeID = "filter-v1"
    func qualify(_ request: FactQualificationRequest) async throws -> FactQualificationResult { throw CancellationError() }
}

/// Envelope identifiers are ASCII when they are written. Every receiver refuses a non-ASCII value at an envelope
/// identifier position, so `DerivationResult` refuses one when it is built,
/// and the device id and package id settings are refused when they are set.
/// Rust twins: `p15_lattice_worker_control_tests::non_ascii_*` and, in the
/// integration program (`--test integration`),
/// `fact_extraction_duty_tests::ascii_refusals::non_ascii_extractor_package_id_is_refused_at_activation`.
@Suite("Derivation identifiers are ASCII at write time", .serialized)
struct DerivationWriteTimeASCIITests {
    /// "Bob’s Mac" with a right single quotation mark (U+2019), the device
    /// name the 2S21f report names.
    private static let deviceName = "Bob\u{2019}s Mac"

    private static func result(producer: String, shape: String = "shape") throws -> DerivationResult {
        let revision = SourceRevision(estateID: "estate", sourceID: "source", contentDigest: "content",
                                      contextRevision: "content-kind:0")
        return try DerivationResult(workKey: WorkKey(sourceRevision: revision, taskID: "task", semanticRecipeID: "recipe",
                catalogID: "catalog", targetPolicyRevision: "policy"),
            producerDeviceID: producer, packageID: "model@1", providerRecipeID: "recipe", qualityProfileID: "profile",
            outcome: .completeEmpty, coverage: DerivationCoverage(requestedShapeIDs: [shape], coveredRangesByShape: [:],
                complete: true),
            artifactRefs: [], createdAt: 0)
    }

    @Test("a non-ASCII producerDeviceID is refused at construction, naming the field")
    func aNonASCIIProducerIsRefused() throws {
        _ = try Self.result(producer: "bobs-mac")
        #expect(throws: DerivationStoreError.invalid("non-ASCII identifier producerDeviceId")) {
            try Self.result(producer: Self.deviceName)
        }
        // A decomposed accent is non-ASCII too, at any identifier field.
        #expect(throws: DerivationStoreError.invalid("non-ASCII identifier coverage.requestedShapeIds")) {
            try Self.result(producer: "bobs-mac", shape: "shape-e\u{0301}")
        }
    }

    private static func open() async throws -> (GeniusLocusKit, EstateHandle) {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "2s21g-ascii-owner")
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixedReferenceTime)
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: Date(timeIntervalSince1970: 1_700_000_000))
        try await kit.permitFactExtractionForTesting(for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        return (kit, handle)
    }

    private static func namesSetting(_ setting: String) -> (any Error) -> Bool {
        { error in
            guard case let .invalidManifest(key, _)? = error as? GeniusLocusKitError else { return false }
            return key == setting
        }
    }

    /// Each package-id source is refused at activation, naming `packageId`:
    /// the fact extractor's `modelID@modelVersion`, the
    /// lattice scorer's and the fact qualifier's package ids.
    @Test("a non-ASCII package id is refused at each activation")
    func nonASCIIPackageIDsAreRefusedAtActivation() async throws {
        let (kit, handle) = try await Self.open()
        let spec = FactExtractorModelSpec(providerID: "provider", modelID: "mod\u{E8}le", modelVersion: "1",
            schemaVersion: "kgfact-extraction-v1", extractorKind: .specializedModel, maximumInputCharacters: 1_024,
            maximumFactsPerSource: 4)
        let extractor = ClosureFactExtractor(spec: spec) { _ in throw CancellationError() }
        await #expect(performing: { _ = try await kit.activateFactExtractor(extractor, recipeID: "recipe", for: handle) },
                      throws: Self.namesSetting("packageId"))
        let catalog = LatticeLabelCatalog(catalogID: "catalog", latticeDigest: String(repeating: "a", count: 64),
            language: "en", depth: 1, labels: [.init(code: "500", labelID: "fdc:500", descriptiveText: "Science",
                hierarchyPath: ["000", "500"])])
        let policy = LatticeScorePolicy(catalogID: "catalog", policyRevision: "v1",
            qualityRanks: ["qualified-filing-en-v1": 1], minimumScoreByProfile: ["qualified-filing-en-v1": 0.5])
        await #expect(performing: {
            try await kit.activateLatticeScorer(.init(scorer: NonASCIIScorer(), catalog: catalog, policy: policy), for: handle)
        }, throws: Self.namesSetting("packageId"))
        let qualification = FactQualificationPolicy(mode: .shadow, profileID: "profile", qualifiedForFiltering: false,
            languages: ["en"], positiveThreshold: 0.8, negativeThreshold: 0.2)
        await #expect(performing: {
            try await kit.activateFactQualifier(NonASCIIQualifier(), policy: qualification, for: handle)
        }, throws: Self.namesSetting("packageId"))
    }

    /// The extractor's recipe id roots every fact envelope's `providerRecipeID`
    /// and its provider id is part of the `qualityProfileID`; the qualifier's
    /// recipe id and its policy's profile id, and the lattice scorer's recipe
    /// and profile ids, are their envelopes' `providerRecipeID` and
    /// `qualityProfileID`. Each is refused at activation when it is not ASCII,
    /// naming the setting. Rust twins (the first in the integration program):
    /// `fact_extraction_duty_tests::ascii_refusals::non_ascii_recipe_and_profile_ids_are_refused_at_activation`,
    /// `p15_lattice_worker_control_tests::non_ascii_lattice_ids_are_refused_at_activation`.
    @Test("a non-ASCII recipe id or profile id is refused at each activation")
    func nonASCIIRecipeAndProfileIDsAreRefusedAtActivation() async throws {
        let (kit, handle) = try await Self.open()
        func spec(provider: String = "provider") -> FactExtractorModelSpec {
            FactExtractorModelSpec(providerID: provider, modelID: "model", modelVersion: "1",
                schemaVersion: "kgfact-extraction-v1", extractorKind: .specializedModel, maximumInputCharacters: 1_024,
                maximumFactsPerSource: 4)
        }
        func extractor(_ spec: FactExtractorModelSpec) -> ClosureFactExtractor {
            ClosureFactExtractor(spec: spec) { _ in throw CancellationError() }
        }
        await #expect(performing: { _ = try await kit.activateFactExtractor(extractor(spec()), recipeID: "recette-\u{E9}", for: handle) },
                      throws: Self.namesSetting("recipeId"))
        await #expect(performing: {
            _ = try await kit.activateFactExtractor(extractor(spec(provider: "fournisseur-e\u{301}")), recipeID: "recipe", for: handle)
        }, throws: Self.namesSetting("providerId"))
        func qualification(_ profile: String) -> FactQualificationPolicy {
            FactQualificationPolicy(mode: .shadow, profileID: profile, qualifiedForFiltering: false,
                languages: ["en"], positiveThreshold: 0.8, negativeThreshold: 0.2)
        }
        await #expect(performing: {
            try await kit.activateFactQualifier(IDQualifier(providerRecipeID: "classifieur-\u{E9}"), policy: qualification("profile"), for: handle)
        }, throws: Self.namesSetting("providerRecipeId"))
        await #expect(performing: {
            try await kit.activateFactQualifier(IDQualifier(), policy: qualification("profil-\u{E9}"), for: handle)
        }, throws: Self.namesSetting("profileId"))
        let catalog = LatticeLabelCatalog(catalogID: "catalog", latticeDigest: String(repeating: "a", count: 64),
            language: "en", depth: 1, labels: [.init(code: "500", labelID: "fdc:500", descriptiveText: "Science",
                hierarchyPath: ["000", "500"])])
        for (scorer, setting) in [(IDScorer(providerRecipeID: "recette-\u{E9}"), "providerRecipeId"),
                                  (IDScorer(policyProfileID: "profil-e\u{301}"), "policyProfileId")] {
            // The profile is qualified in the policy, so only the ASCII rule refuses it.
            let policy = LatticeScorePolicy(catalogID: "catalog", policyRevision: "v1",
                qualityRanks: [scorer.policyProfileID: 1], minimumScoreByProfile: [scorer.policyProfileID: 0.5])
            await #expect(performing: {
                try await kit.activateLatticeScorer(.init(scorer: scorer, catalog: catalog, policy: policy), for: handle)
            }, throws: Self.namesSetting(setting))
        }
        // ASCII ids activate.
        _ = try await kit.activateFactExtractor(extractor(spec()), recipeID: "recipe", for: handle)
        try await kit.activateFactQualifier(IDQualifier(), policy: qualification("profile"), for: handle)
        try await kit.activateLatticeScorer(.init(scorer: IDScorer(), catalog: catalog, policy: LatticeScorePolicy(
            catalogID: "catalog", policyRevision: "v1", qualityRanks: ["qualified-filing-en-v1": 1],
            minimumScoreByProfile: ["qualified-filing-en-v1": 0.5])), for: handle)
    }

    /// The filing policy's catalog id and revision become every filing work
    /// key's `catalogId` and `targetPolicyRevision`, so a non-ASCII value is
    /// refused at activation, naming the setting. The qualifier's template
    /// catalog id is also held to ASCII; that setting exists only in Rust.
    /// Rust twin:
    /// `non_ascii_lattice_policy_ids_are_refused_at_activation`.
    @Test("a non-ASCII lattice policy catalog id or revision is refused at activation")
    func nonASCIILatticePolicyIDsAreRefusedAtActivation() async throws {
        let (kit, handle) = try await Self.open()
        func catalog(_ id: String) -> LatticeLabelCatalog {
            LatticeLabelCatalog(catalogID: id, latticeDigest: String(repeating: "a", count: 64),
                language: "en", depth: 1, labels: [.init(code: "500", labelID: "fdc:500", descriptiveText: "Science",
                    hierarchyPath: ["000", "500"])])
        }
        func policy(catalog: String, revision: String) -> LatticeScorePolicy {
            LatticeScorePolicy(catalogID: catalog, policyRevision: revision, qualityRanks: ["qualified-filing-en-v1": 1],
                               minimumScoreByProfile: ["qualified-filing-en-v1": 0.5])
        }
        // The catalog carries the same id, so only the ASCII rule refuses it.
        await #expect(performing: {
            try await kit.activateLatticeScorer(.init(scorer: IDScorer(), catalog: catalog("catalogue-\u{E9}"),
                policy: policy(catalog: "catalogue-\u{E9}", revision: "v1")), for: handle)
        }, throws: Self.namesSetting("catalogId"))
        await #expect(performing: {
            try await kit.activateLatticeScorer(.init(scorer: IDScorer(), catalog: catalog("catalog"),
                policy: policy(catalog: "catalog", revision: "re\u{301}vision-v1")), for: handle)
        }, throws: Self.namesSetting("policyRevision"))
        try await kit.activateLatticeScorer(.init(scorer: IDScorer(), catalog: catalog("catalog"),
            policy: policy(catalog: "catalog", revision: "v1")), for: handle)
    }

    @Test("a non-ASCII localDeviceID is refused when it is set, naming the setting")
    func aNonASCIILocalDeviceIsRefused() async throws {
        let (kit, handle) = try await Self.open()
        func configuration(_ device: String) -> PreferredWorkerConfiguration {
            .init(localDeviceID: device, language: "en", authorizedScopeRef: "scope", catalog: [], resourceClass: .desktop)
        }
        await #expect(performing: { try await kit.configurePreferredWorker(configuration(Self.deviceName), for: handle) },
                      throws: Self.namesSetting("localDeviceId"))
        try await kit.configurePreferredWorker(configuration("bobs-mac"), for: handle)
    }
}
