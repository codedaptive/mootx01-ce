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

private actor EligibilityInputs {
    var input: LocalExecutionInput
    init(_ input: LocalExecutionInput) { self.input = input }
    func set(_ input: LocalExecutionInput) { self.input = input }
}
private actor EligibilityCalls { var count = 0; func call() { count += 1 } }
private struct EligibilityScorer: LatticeScorer {
    let calls = EligibilityCalls()
    let packageID = "shared-classifier-package", providerRecipeID = "filing-recipe-v1", policyProfileID = "qualified-filing-en-v1"
    let supportedLanguages: Set<String> = ["en"]
    let labelLimit = 14, inputLimit = 4096
    func score(request: LatticeScoreRequest) async throws -> LatticeScoreResult {
        await calls.call()
        return LatticeScoreResult.validate(request: request, packageID: packageID, providerRecipeID: providerRecipeID,
            policyProfileID: policyProfileID, scores: [.init(code: "600", rawScore: 0.91, scoreKind: .sigmoid),
                .init(code: "500", rawScore: 0.12, scoreKind: .sigmoid)],
            coveredLabelIDs: request.catalog.labels.map(\.labelID), inputTruncated: false)
    }
}
@Suite("P15 local resource eligibility", .serialized)
struct P15LocalExecutionEligibilityTests {
    let now = Date(timeIntervalSince1970: 1_700_000_000)
    func mobile(_ thermal: LocalThermalState = .nominal, _ power: LocalPowerState = .external,
                _ lifecycle: LocalLifecycleState = .foreground, lowPower: Bool = false) -> LocalExecutionInput {
        .init(resourceClass: .mobile, thermal: thermal, power: power, lifecycle: lifecycle, lowPowerMode: lowPower)
    }
    @Test func fixedInputsNeverInferPowerOrForegroundPermission() {
        let cases: [(LocalExecutionInput?, LocalExecutionRequest, DeviceExecutionMode, String, Int)] = [
            (mobile(), .backgroundBatch, .auto, "localResourcesAvailable", 32),
            (mobile(.fair), .backgroundBatch, .auto, "localResourcesAvailable", 32),
            (mobile(.serious), .backgroundBatch, .local, "thermalPressure", 0),
            (mobile(.critical), .foregroundSingleSource, .local, "thermalPressure", 0),
            (mobile(.unknown), .backgroundBatch, .auto, "thermalUnknown", 0),
            (mobile(.nominal, .unknown), .foregroundSingleSource, .local, "powerUnknown", 0),
            (mobile(.nominal, .battery), .backgroundBatch, .local, "externalPowerRequired", 0),
            (mobile(.nominal, .battery), .foregroundSingleSource, .local, "explicitForegroundLocal", 1),
            (mobile(.nominal, .external, .background), .backgroundBatch, .auto, "mobileAppInactive", 0),
            (mobile(.nominal, .external, .inactive), .foregroundSingleSource, .local, "foregroundRequired", 0),
            (mobile(lowPower: true), .backgroundBatch, .auto, "lowPowerMode", 0),
            (mobile(), .foregroundSingleSource, .deferToPartner, "explicitLocalPreferenceRequired", 0),
            (nil, .foregroundSingleSource, .local, "lifecycleUnknown", 0),
            (nil, .backgroundBatch, .auto, "legacyHostAdmission", 32),
        ]
        for (input, request, mode, reason, count) in cases {
            let result = LocalExecutionAdmission.evaluate(input, request: request, mode: mode)
            #expect(result.reason == reason && result.maximumSources == count)
            #expect(result.runnable == (count > 0))
        }
    }
    @Test func factDutyWaitsWithoutCatalogThenHonorsExplicitSingleSourceAndDisable() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "p15-resource")
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        try await kit.permitFactExtractionForTesting(for: handle, now: now)
        for (i, content) in ["Jack likes tea.", "Jill likes coffee."].enumerated() {
            _ = try await kit.capture(handle, CaptureFrame(content: content, channel: .typed, room: "facts",
                latticeAnchor: LatticeAnchor(udcCode: "000"), addedBy: "test", embeddingModelID: "test-v1", eventTime: now), now: now.addingTimeInterval(TimeInterval(i)))
        }
        let calls = EligibilityCalls()
        let spec = FactExtractorModelSpec(providerID: "fixture", modelID: "fixture", modelVersion: "1", schemaVersion: "kgfact-extraction-v1",
            extractorKind: .specializedModel, maximumInputCharacters: 16000, maximumFactsPerSource: 8)
        let extractor = ClosureFactExtractor(spec: spec) { request in
            await calls.call()
            return FactExtractionResponse(sourceDigest: request.sourceDigest, providerID: spec.providerID, modelID: spec.modelID,
                modelVersion: spec.modelVersion, schemaVersion: spec.schemaVersion, candidates: [])
        }
        _ = try await kit.activateFactExtractor(extractor, recipeID: "recipe", for: handle)
        let inputs = EligibilityInputs(mobile(.critical))
        try await kit.setLocalExecutionInputProvider({ await inputs.input }, for: handle)
        _ = try await kit.runFactExtractionBatch(handle, now: now)
        let held = try await kit.factExtractionWorkStatus(handle, now: now)
        #expect(held.waitingResource == 2 && held.runnable == 0)
        #expect(held.detail.contains("thermalPressure"))
        #expect(await calls.count == 0)
        let recipe = GeniusLocusKit.factWorkflowRecipe("recipe", spec: spec)
        let profile = QualifiedWorkerProfile(taskID: "fact-extraction", language: "en", shapeIDs: ["legacy.extract_all"],
            packageID: "fixture@1", providerRecipeID: recipe, contractVersion: 1, qualityProfileID: "small", rank: 1)
        let unsupported = QualifiedWorkerProfile(taskID: "fact-extraction", language: "en", shapeIDs: ["legacy.extract_all"],
            packageID: "uninstalled-large", providerRecipeID: "absent", contractVersion: 1, qualityProfileID: "large", rank: 2)
        try await kit.configurePreferredWorker(.init(localDeviceID: "phone", language: "en", authorizedScopeRef: "scope",
            catalog: [profile, unsupported], resourceClass: .mobile), for: handle)
        let choices = try await kit.localWorkerChoices(for: handle, taskID: "fact-extraction")
        #expect(choices == [profile])
        try await kit.setDeviceExecutionPreference(.init(deviceID: "phone", taskID: "fact-extraction", mode: .local, localBudget: .mobile), for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        await inputs.set(mobile(.nominal, .battery))
        _ = try await kit.runFactExtractionBatch(handle, now: now)
        #expect(await calls.count == 0, "local preference alone is not a foreground request")
        let first = try await kit.runFactExtractionBatch(handle, now: now, executionRequest: .foregroundSingleSource)
        #expect(first.completedSources == 1)
        #expect(await calls.count == 1)
        try await kit.setFactExtractionEnabled(false, for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        _ = try await kit.runFactExtractionBatch(handle, now: now, executionRequest: .foregroundSingleSource)
        #expect(await calls.count == 1)
        try await kit.setFactExtractionEnabled(true, for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        try await kit.setDeviceExecutionPreference(.init(deviceID: "phone", taskID: "fact-extraction", mode: .deferToPartner,
            localBudget: .mobile, fallback: .remainDeferred), for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        _ = try await kit.runFactExtractionBatch(handle, now: now, executionRequest: .foregroundSingleSource)
        #expect(await calls.count == 1)
        try await kit.setDeviceExecutionPreference(.init(deviceID: "phone", taskID: "fact-extraction", mode: .local, localBudget: .mobile), for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        let second = try await kit.runFactExtractionBatch(handle, now: now, executionRequest: .foregroundSingleSource)
        #expect(second.completedSources == 1)
        #expect(await calls.count == 2)
        try await kit.close(handle)
    }
    @Test func filingDutyUsesLiveLifecycleAndBoundsForegroundRequests() async throws {
        let fixture = P15LatticeWorkerControlTests()
        let (kit, handle, catalog, policy) = try await fixture.fixture()
        try await fixture.capture(kit, handle)
        try await fixture.capture(kit, handle, text: "Another circuit analysis note.")
        try await fixture.configure(kit, handle, device: "phone")
        let scorer = EligibilityScorer()
        try await kit.activateLatticeScorer(.init(scorer: scorer, catalog: catalog, policy: policy), for: handle)
        let choices = try await kit.localWorkerChoices(for: handle, taskID: "lattice-score")
        #expect(choices.count == 1)
        let inputs = EligibilityInputs(mobile(.nominal, .battery))
        try await kit.setLocalExecutionInputProvider({ await inputs.input }, for: handle)
        try await kit.setDeviceExecutionPreference(.init(deviceID: "phone", taskID: "lattice-score", mode: .local, localBudget: .mobile), for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        let held = try await kit.runLatticeScoreBatch(handle, scorer: scorer, catalog: catalog, policy: policy, now: now)
        #expect(held.waitingResource == 2 && held.scored == 0)
        #expect(held.waitingResourceReason == "externalPowerRequired")
        #expect(await scorer.calls.count == 0)
        let first = try await kit.runLatticeScoreBatch(handle, scorer: scorer, catalog: catalog, policy: policy, now: now, executionRequest: .foregroundSingleSource)
        #expect(first.scored == 1)
        await inputs.set(mobile(.nominal, .external, .background))
        let suspended = try await kit.runLatticeScoreBatch(handle, scorer: scorer, catalog: catalog, policy: policy, now: now)
        #expect(suspended.waitingResource == 1 && suspended.scored == 0)
        #expect(await scorer.calls.count == 1)
        await inputs.set(mobile())
        let second = try await kit.runLatticeScoreBatch(handle, scorer: scorer, catalog: catalog, policy: policy, now: now)
        #expect(second.scored == 1)
        #expect(await scorer.calls.count == 2)
        try await kit.close(handle)
    }
    @Test func closeDropsApplicationTelemetryProvider() async throws {
        let fixture = P15LatticeWorkerControlTests()
        let (kit, handle, _, _) = try await fixture.fixture()
        var inputs: EligibilityInputs? = EligibilityInputs(mobile())
        weak var retained = inputs
        try await kit.setLocalExecutionInputProvider({ [held = inputs!] in await held.input }, for: handle)
        inputs = nil
        #expect(retained != nil)
        try await kit.close(handle)
        #expect(retained == nil)
    }
}
