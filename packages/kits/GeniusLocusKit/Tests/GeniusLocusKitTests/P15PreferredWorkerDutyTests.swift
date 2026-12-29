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

private actor P15Calls {
    var count = 0
    func call() { count += 1 }
}

@Suite("P15 preferred worker actual duty", .serialized)
struct P15PreferredWorkerDutyTests {
    let now: Int64 = 1_700_000_000_000
    func registration(_ device: String, _ quality: String, _ resource: WorkerResourceClass) -> ProviderRegistration {
        ProviderRegistration(id: device == "phone" ? "00000000-0000-4000-8000-000000000001" : "00000000-0000-4000-8000-000000000002",
            deviceID: device, taskID: "fact-extraction", packageID: quality, providerRecipeID: "recipe",
            contractVersion: 1, qualityProfileID: quality, languageSet: ["en"], shapeIDs: ["legacy.extract_all"],
            authorizedScopeRef: "scope", resourceClass: resource, readiness: .lazyReady,
            issuedAt: now, expiresAt: now + 86_400_000, recordRevision: HLC(physicalTime: now, logicalCount: 0, nodeID: 0))
    }
    func profile(_ quality: String, _ rank: Int) -> QualifiedWorkerProfile {
        .init(taskID: "fact-extraction", language: "en", shapeIDs: ["legacy.extract_all"], packageID: quality,
              providerRecipeID: "recipe", contractVersion: 1, qualityProfileID: quality, rank: rank)
    }
    func work() -> WorkKey {
        WorkKey(sourceRevision: .init(estateID: "estate", sourceID: "source", contentDigest: String(repeating: "a", count: 64), contextRevision: "1"),
                taskID: "fact-extraction", semanticRecipeID: "recipe", catalogID: "catalog", targetPolicyRevision: "1")
    }
    @Test func qualifiedOrderingOverridesWaitExpiryAndLanguage() throws {
        let phone = registration("phone", "small", .mobile), desktop = registration("desktop", "large", .desktop)
        let catalog = [profile("small", 1), profile("large", 2)]
        func choose(_ mode: DeviceExecutionMode = .auto, _ time: Int64? = nil, _ language: String = "en",
                    _ registrations: [ProviderRegistration]? = nil, _ claims: [WorkClaim] = []) -> PreferredWorkerDecision {
            PreferredWorkerSelector.select(work: work(), language: language, shapeIDs: ["legacy.extract_all"], scopeRef: "scope",
                localDeviceID: "phone", feature: .init(taskID: "fact-extraction"),
                device: .init(deviceID: "phone", taskID: "fact-extraction", mode: mode, localBudget: .mobile, remoteWaitMillis: 100),
                registrations: registrations ?? [phone, desktop], claims: claims, catalog: catalog,
                firstOwedAt: now, now: time ?? now)
        }
        #expect(choose().execution == .deferred)
        #expect(choose(.local).execution == .local)
        #expect(choose(.auto, now + 100).reason == "remoteWaitExpiredLocalFallback")
        #expect(choose(.auto, nil, "fr").execution == .unavailable)
        #expect(choose(.auto, nil, "en", [phone]).execution == .local)
        let claim = WorkClaim(id: UUID().uuidString, sourceID: "source", workKeyDigest: try work().digest(), deviceID: "desktop",
            registrationID: desktop.id, selectionPolicyRevision: "preferred-worker-v1", issuedAt: now,
            expiresAt: now + 200, recordRevision: HLC(physicalTime: now, logicalCount: 0, nodeID: 0))
        #expect(choose(.local, now + 100, "en", nil, [claim]).execution == .deferred)
        #expect(choose(.local, now + 201, "en", nil, [claim]).execution == .local)
        let equal = PreferredWorkerSelector.select(work: work(), language: "en", shapeIDs: ["legacy.extract_all"], scopeRef: "scope",
            localDeviceID: "phone", feature: .init(taskID: "fact-extraction"), device: .init(deviceID: "phone", taskID: "fact-extraction", localBudget: .mobile),
            registrations: [phone, desktop], claims: [], catalog: [profile("small", 1), profile("large", 1)], firstOwedAt: now, now: now)
        #expect(equal.selectedDeviceID == "desktop")
    }

    @Test func actualDutySuppressesPhoneAndRunsDesktopOnce() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "p15")
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixedReferenceTime)
        let date = Date(timeIntervalSince1970: Double(now) / 1000)
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: date)
        try await kit.permitFactExtractionForTesting(for: handle, now: date)
        _ = try await kit.capture(handle, CaptureFrame(content: "Jack likes tea.", channel: .typed, room: "facts",
            latticeAnchor: LatticeAnchor(udcCode: "000"), addedBy: "test", embeddingModelID: "test-v1", eventTime: date), now: date)
        let calls = P15Calls()
        let spec = FactExtractorModelSpec(providerID: "fixture", modelID: "fixture", modelVersion: "1", schemaVersion: "kgfact-extraction-v1",
            extractorKind: .specializedModel, maximumInputCharacters: 16000, maximumFactsPerSource: 8)
        let extractor = ClosureFactExtractor(spec: spec) { request in
            await calls.call()
            return FactExtractionResponse(sourceDigest: request.sourceDigest, providerID: spec.providerID, modelID: spec.modelID,
                modelVersion: spec.modelVersion, schemaVersion: spec.schemaVersion, candidates: [])
        }
        let activeRecipe = GeniusLocusKit.factWorkflowRecipe("recipe", spec: spec)
        let catalog = ["small", "large"].enumerated().map { index, quality in
            QualifiedWorkerProfile(taskID: "fact-extraction", language: "en", shapeIDs: ["legacy.extract_all"],
                packageID: "fixture@1", providerRecipeID: activeRecipe, contractVersion: 1, qualityProfileID: quality, rank: index + 1)
        }
        func installed(_ device: String, _ quality: String, _ resource: WorkerResourceClass) -> ProviderRegistration {
            let old = registration(device, quality, resource)
            return ProviderRegistration(id: old.id, deviceID: device, taskID: old.taskID, packageID: "fixture@1", providerRecipeID: activeRecipe,
                contractVersion: 1, qualityProfileID: quality, languageSet: ["en"], shapeIDs: ["legacy.extract_all"], authorizedScopeRef: "scope",
                resourceClass: resource, readiness: .lazyReady, issuedAt: now, expiresAt: now + 86_400_000, recordRevision: old.recordRevision)
        }
        try await kit.configurePreferredWorker(.init(localDeviceID: "phone", language: "en", authorizedScopeRef: "scope", catalog: catalog, resourceClass: .mobile), for: handle)
        try await kit.registerProvider(installed("phone", "small", .mobile), for: handle, now: now)
        try await kit.registerProvider(installed("desktop", "large", .desktop), for: handle, now: now)
        let before = try await kit.factExtractionWorkStatus(handle, now: date)
        #expect(before.deferred == 1 && before.runnable == 0 && !before.extractorRegistered)
        _ = try await kit.activateFactExtractor(extractor, recipeID: "recipe", for: handle)
        let deferred = try await kit.runFactExtractionBatch(handle, now: date)
        #expect(deferred.deferredSources == 1)
        #expect(await calls.count == 0, "phone actual extractor invocation count")
        try await kit.configurePreferredWorker(.init(localDeviceID: "desktop", language: "en", authorizedScopeRef: "scope", catalog: catalog, resourceClass: .desktop), for: handle)
        let paid = try await kit.runFactExtractionBatch(handle, now: date)
        #expect(paid.completedSources == 1)
        _ = try await kit.runFactExtractionBatch(handle, now: date)
        #expect(await calls.count == 1, "desktop actual extractor invocation count; no replay")
        try await kit.close(handle)
    }
    @Test func persistedWaitStatusCountsEverySourceAndFallbackRunsLocally() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "p15")
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixedReferenceTime)
        let date = Date(timeIntervalSince1970: Double(now) / 1000)
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: date)
        try await kit.permitFactExtractionForTesting(for: handle, now: date)
        _ = try await kit.capture(handle, CaptureFrame(content: "Jack likes tea.", channel: .typed, room: "facts",
            latticeAnchor: LatticeAnchor(udcCode: "000"), addedBy: "test", embeddingModelID: "test-v1", eventTime: date), now: date)
        let calls = P15Calls()
        let spec = FactExtractorModelSpec(providerID: "fixture", modelID: "fixture", modelVersion: "1", schemaVersion: "kgfact-extraction-v1",
            extractorKind: .specializedModel, maximumInputCharacters: 16000, maximumFactsPerSource: 8)
        let extractor = ClosureFactExtractor(spec: spec) { request in
            await calls.call()
            return FactExtractionResponse(sourceDigest: request.sourceDigest, providerID: spec.providerID, modelID: spec.modelID,
                modelVersion: spec.modelVersion, schemaVersion: spec.schemaVersion, candidates: [])
        }
        let activeRecipe = GeniusLocusKit.factWorkflowRecipe("recipe", spec: spec)
        let catalog = ["small", "large"].enumerated().map { index, quality in
            QualifiedWorkerProfile(taskID: "fact-extraction", language: "en", shapeIDs: ["legacy.extract_all"],
                packageID: "fixture@1", providerRecipeID: activeRecipe, contractVersion: 1, qualityProfileID: quality, rank: index + 1)
        }
        func installed(_ device: String, _ quality: String, _ resource: WorkerResourceClass) -> ProviderRegistration {
            let old = registration(device, quality, resource)
            return ProviderRegistration(id: old.id, deviceID: device, taskID: old.taskID, packageID: "fixture@1", providerRecipeID: activeRecipe,
                contractVersion: 1, qualityProfileID: quality, languageSet: ["en"], shapeIDs: ["legacy.extract_all"], authorizedScopeRef: "scope",
                resourceClass: resource, readiness: .lazyReady, issuedAt: now, expiresAt: now + 86_400_000, recordRevision: old.recordRevision)
        }
        _ = try await kit.capture(handle, CaptureFrame(content: "Jill likes coffee.", channel: .typed,
            room: "p15", latticeAnchor: LatticeAnchor(udcCode: "000"), addedBy: "test", embeddingModelID: "test-v1", eventTime: date), now: date.addingTimeInterval(1))
        try await kit.configurePreferredWorker(.init(localDeviceID: "phone", language: "en", authorizedScopeRef: "scope", catalog: catalog, resourceClass: .mobile), for: handle)
        try await kit.registerProvider(installed("phone", "small", .mobile), for: handle, now: now)
        try await kit.registerProvider(installed("desktop", "large", .desktop), for: handle, now: now)
        let before = try await kit.factExtractionWorkStatus(handle, now: date)
        #expect(before.deferred == 2 && before.runnable == 0 && !before.extractorRegistered)
        _ = try await kit.activateFactExtractor(extractor, recipeID: "recipe", for: handle)
        let deferred = try await kit.runFactExtractionBatch(handle, now: date)
        #expect(deferred.deferredSources == 2)
        #expect(await calls.count == 0, "phone actual extractor invocation count")
        let held = try await kit.factExtractionWorkStatus(handle, now: date)
        #expect(held.deferred == 2 && held.runnable == 0)
        try await kit.setDeviceExecutionPreference(.init(deviceID: "phone", taskID: "fact-extraction",
            remoteWaitMillis: 1_000), for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        let later = date.addingTimeInterval(2)
        let eligible = try await kit.factExtractionWorkStatus(handle, now: later)
        #expect(eligible.runnable == 2 && eligible.deferred == 0)
        #expect(eligible.workerReason == "remoteWaitExpiredLocalFallback")
        let paid = try await kit.runFactExtractionBatch(handle, now: later)
        #expect(paid.completedSources == 2)
        #expect(await calls.count == 2)
        let settled = try await kit.factExtractionWorkStatus(handle, now: later)
        #expect(settled.runnable == 0)
        try await kit.close(handle)
    }
    @Test func featureDisableWithoutWorkerConfigurationSuppressesActualExtractor() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "p15")
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixedReferenceTime)
        let date = Date(timeIntervalSince1970: Double(now) / 1000)
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: date)
        try await kit.permitFactExtractionForTesting(for: handle, now: date)
        _ = try await kit.capture(handle, CaptureFrame(content: "Jack likes tea.", channel: .typed, room: "facts",
            latticeAnchor: LatticeAnchor(udcCode: "000"), addedBy: "test", embeddingModelID: "test-v1", eventTime: date), now: date)
        let calls = P15Calls()
        let spec = FactExtractorModelSpec(providerID: "fixture", modelID: "fixture", modelVersion: "1", schemaVersion: "kgfact-extraction-v1",
            extractorKind: .specializedModel, maximumInputCharacters: 16000, maximumFactsPerSource: 8)
        let extractor = ClosureFactExtractor(spec: spec) { request in
            await calls.call()
            return FactExtractionResponse(sourceDigest: request.sourceDigest, providerID: spec.providerID, modelID: spec.modelID,
                modelVersion: spec.modelVersion, schemaVersion: spec.schemaVersion, candidates: [])
        }
        _ = try await kit.activateFactExtractor(extractor, recipeID: "recipe", for: handle)
        try await kit.setFactExtractionEnabled(false, for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        _ = try await kit.runFactExtractionBatch(handle, now: date)
        #expect(await calls.count == 0)
        let held = try await kit.factExtractionWorkStatus(handle, now: date)
        #expect(held.disabled == 1 && held.runnable == 0)
        let disabledWork = work()
        let decision = try await kit.preferredProducer(work: disabledWork, shapeIDs: ["legacy.extract_all"], firstOwedAt: now,
            for: handle, now: now)
        #expect(decision?.execution == .disabled)
        try await kit.setFactExtractionEnabled(true, for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        let paid = try await kit.runFactExtractionBatch(handle, now: date)
        #expect(paid.completedSources == 1)
        #expect(await calls.count == 1)
        try await kit.close(handle)
    }
    @Test func claimHeartbeatAndExpiryTakeoverUseFixedClock() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: PreferredWorkerStore.schemaDeclaration)
        let store = PreferredWorkerStore(storage: storage)
        let policy = CoordinationPolicy(claimDurationMillis: 60, renewBeforeExpiryMillis: 20)
        let local = PreferredWorkerDecision(execution: .local, selectedDeviceID: "phone", registrationID: "local", reason: "test", reconsiderAt: nil)
        let first = try #require(try await store.claim(workKey: work(), decision: local, localDeviceID: "phone", now: now, policy: policy))
        let unchanged = try #require(try await store.claim(workKey: work(), decision: local, localDeviceID: "phone", now: now + 10, policy: policy))
        #expect(first == unchanged)
        let renewed = try #require(try await store.claim(workKey: work(), decision: local, localDeviceID: "phone", now: now + 41, policy: policy))
        #expect(renewed.id == first.id && renewed.issuedAt == first.issuedAt && renewed.expiresAt == now + 101)
        #expect(renewed.sourceID == "source")
        let remote = PreferredWorkerDecision(execution: .local, selectedDeviceID: "desktop", registrationID: "remote", reason: "takeover", reconsiderAt: nil)
        #expect(try await store.claim(workKey: work(), decision: remote, localDeviceID: "desktop", now: now + 100, policy: policy) == nil)
        #expect(try await store.claim(workKey: work(), decision: remote, localDeviceID: "desktop", now: now + 102, policy: policy) != nil)
    }

    @Test func configurationAndPublicPreferenceRoundTrip() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent("p15-config-" + UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let config = PreferredWorkerConfiguration(localDeviceID: "phone", language: "en", authorizedScopeRef: "scope",
            catalog: [profile("small", 1)], resourceClass: .mobile,
            policy: .init(registrationMaxAgeMillis: 2 * 86_400_000))
        try JSONEncoder().encode(config).write(to: directory.appendingPathComponent("qualified-workers.json"))
        let configuration = try PreferredWorkerConfiguration.load(directory: directory)
        let loaded = try #require(configuration)
        #expect(loaded.localDeviceID == "phone" && loaded.catalog == config.catalog)
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "p15-settings")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixedReferenceTime)
        try await storage.open(schema: PreferredWorkerStore.schemaDeclaration)
        try await kit.configurePreferredWorker(loaded, for: handle)
        var advertised = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(registration("phone", "small", .mobile))) as? [String: Any])
        advertised["expiresAt"] = now + 2 * 86_400_000
        let longerLived = try JSONDecoder().decode(ProviderRegistration.self, from: JSONSerialization.data(withJSONObject: advertised))
        try await kit.registerProvider(longerLived, for: handle, now: now)
        #expect(try await PreferredWorkerStore(storage: storage).registrations(taskID: "fact-extraction").first?.expiresAt == now + 2 * 86_400_000)
        let raw = #"{"deviceId":"phone","taskId":"fact-extraction","mode":"defer","localBudget":"mobile","remoteWaitMillis":100,"fallback":"remainDeferred"}"#
        let key = "device_execution.phone.fact-extraction"
        try await kit.setWorkerPreferenceJSON(key: key, value: raw, for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        let stored = try #require(try await kit.workerPreferenceJSON(key: key, for: handle))
        let value = try JSONDecoder().decode(DeviceExecutionPreference.self, from: Data(stored.utf8))
        #expect(value.mode == .deferToPartner && value.remoteWaitMillis == 100)
        await kit.clearPreferredWorkerConfiguration(for: handle)
        let listed = try await kit.workerPreferences(for: handle)
        #expect(listed[key] == stored)
        // Neither feature row is stored here, so both list as their absent
        // defaults, keys sorted at every level (the bytes Rust prints too).
        #expect(listed["feature_preference.fact-extraction"]
            == #"{"enabled":false,"taskId":"fact-extraction","upgradePolicy":{"maximumSourcesPerBatch":1,"mode":"disabled","workKeys":[]}}"#)
        #expect(listed["feature_preference.lattice-score"]
            == #"{"enabled":true,"taskId":"lattice-score","upgradePolicy":{"maximumSourcesPerBatch":1,"mode":"disabled","workKeys":[]}}"#)
        do { try await kit.setWorkerPreferenceJSON(key: "device_execution.desktop.fact-extraction", value: raw, for: handle, now: Date(timeIntervalSince1970: 1_700_000_000)); Issue.record("identity mismatch accepted") }
        catch { }
        try await kit.close(handle)
        let reopened = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixedReferenceTime)
        let reopenedValues = try await kit.workerPreferences(for: reopened)
        #expect(reopenedValues[key] == stored)
        try await kit.close(reopened)
    }

    @Test func sharedHLCJSONFixtureRoundTripsPayloadsAndStoredRevision() async throws {
        let fixtureURL = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Fixtures/adr032033/P15-worker-hlc.json")
        let fixture = try #require(JSONSerialization.jsonObject(with: Data(contentsOf: fixtureURL)) as? [String: Any])
        let registrationObject = try #require(fixture["registration"] as? [String: Any])
        let claimObject = try #require(fixture["claim"] as? [String: Any])
        let registration = try JSONDecoder().decode(ProviderRegistration.self,
            from: JSONSerialization.data(withJSONObject: registrationObject))
        let claim = try JSONDecoder().decode(WorkClaim.self,
            from: JSONSerialization.data(withJSONObject: claimObject))
        #expect(registration.recordRevision == HLC(physicalTime: now, logicalCount: 7, nodeID: -42))
        #expect(claim.recordRevision == registration.recordRevision)
        let registrationEncoded = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(registration)) as? NSDictionary)
        let claimEncoded = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(claim)) as? NSDictionary)
        #expect(registrationEncoded.isEqual(to: registrationObject))
        #expect(claimEncoded.isEqual(to: claimObject))
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: PreferredWorkerStore.schemaDeclaration)
        let workers = PreferredWorkerStore(storage: storage)
        try await workers.register(registration, now: now)
        #expect(try await workers.registrations(taskID: "fact-extraction") == [registration])
        let rows = try await storage.rowStore.query(table: "model_provider_registrations", where: nil,
            orderBy: [], limit: 1, offset: nil)
        guard case .blob(let bytes)? = rows.first?.values["record_revision"] else {
            Issue.record("missing stored HLC payload"); return
        }
        let stored = try #require(JSONSerialization.jsonObject(with: bytes) as? NSDictionary)
        let expected = try #require(registrationObject["recordRevision"] as? [String: Any])
        #expect(stored.isEqual(to: expected))
        #expect(stored["nodeId"] == nil)
    }

}
