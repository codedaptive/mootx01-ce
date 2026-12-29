// FactExtractionWithoutPackageTests.swift
//
// With no fact extractor available, resolution and duty cycles respect the preference,
// a rebuild detaches the extractor an earlier build activated, and reconciliation logs
// once per entry into the unregistered state. This file keeps the related resolution,
// duty-cycle, rebuild, and reconciliation cases together.
// The "silent while off" and "starts and dreams" tests' twin: rust/tests/fact_extraction_without_package_tests.rs.

import Foundation
import FactExtractionKit
import Testing
@testable import AriaMCP
@testable import AriaResident
@testable import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory

private struct NotANewEstateDatabase: Error {
    let state: EstateDatabaseState
}

// Fixed so the estate's provisioning instant does not depend on the wall clock.
private let estateOpenInstant = Date(timeIntervalSince1970: 1_700_000_000)

private func openTestEstate() async throws -> (GeniusLocusKit, EstateHandle) {
    let kit = GeniusLocusKit()
    let owner = OwnerCredentials(ownerIdentifier: "fact-extraction-without-package-tests")
    let storage = InMemoryStorage(
        configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    let state = try await EstateDatabaseClassifier.classify(storage: storage)
    guard case .new(let newDatabase) = state else { throw NotANewEstateDatabase(state: state) }
    let params = EstateProvisionParams(
        estateName: "Fact Extraction Without Package Test Estate",
        kind: .glk, zoomWindowLow: 1, zoomWindowHigh: 10,
        frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral)
    let handle = try await kit.provision(
        newDatabase: newDatabase, storage: storage, owner: owner, params: params,
        embeddingModels: [.deterministic], now: estateOpenInstant)
    return (kit, handle)
}

private final class CapturedLines: @unchecked Sendable {
    private let lock = NSLock()
    private var storage: [String] = []

    func append(_ line: String) {
        lock.lock()
        defer { lock.unlock() }
        storage.append(line)
    }

    var lines: [String] {
        lock.lock()
        defer { lock.unlock() }
        return storage
    }
}

private actor FactoryCalls {
    private(set) var count = 0
    func increment() { count += 1 }
}

private struct EarlierExtractor: FactExtractor {
    let spec = FactExtractorModelSpec(
        providerID: "test", modelID: "test", modelVersion: "1", schemaVersion: "1",
        extractorKind: .specializedModel, maximumInputCharacters: 100, maximumFactsPerSource: 1)

    func extract(_ request: FactExtractionRequest) async throws -> FactExtractionResponse {
        throw FactExtractionError.unavailable("not used")
    }
}

@Suite("fact extraction without package")
struct FactExtractionWithoutPackageTests {
    @Test("a rebuild that finds no extractor detaches the earlier one")
    func rebuildWithoutExtractorDetachesEarlierOne() async throws {
        let (kit, handle) = try await openTestEstate()
        defer { Task { try? await kit.close(handle) } }
        try await kit.provisionPreference(.factExtraction, .on, for: handle, now: Date())
        try await kit.activateFactExtractor(EarlierExtractor(), recipeID: "earlier", for: handle)
        #expect(await kit.registeredFactExtractor(for: handle) != nil)

        let spec = await AriaResident.makeFactExtractionSpec(
            factExtractorFactory: { nil }, cadenceSeconds: 300, kit: kit, handle: handle, secret: nil)
        #expect(spec == nil)
        #expect(await kit.registeredFactExtractor(for: handle) == nil)
    }

    @Test("fact extraction without package is silent while off")
    func factExtractionWithoutPackageIsSilentWhileOff() async throws {
        let (kit, handle) = try await openTestEstate()
        defer { Task { try? await kit.close(handle) } }
        try await kit.provisionPreference(.factExtraction, .off, for: handle, now: Date())

        let resolutionLines = CapturedLines()
        let cycle = await StderrLogger.$lineObserver.withValue({ resolutionLines.append($0) }) {
            await AriaResident.resolveFactExtractionCycle(
                setting: .off, extractor: nil, kit: kit, handle: handle, secret: nil)
        }
        #expect(cycle == nil)
        #expect(resolutionLines.lines.isEmpty)

        let dutyLines = CapturedLines()
        let report = try await StderrLogger.$lineObserver.withValue({ dutyLines.append($0) }) {
            try await AriaResident.runFactExtractionDutyCycle(kit: kit, handle: handle, now: Date())
        }
        #expect(report == nil)
        #expect(dutyLines.lines.isEmpty)
        #expect(try await kit.dutyDebt(.factExtraction, in: handle, now: estateOpenInstant) == 0)
    }

    @Test("fact extraction without package starts and dreams without a fault while on")
    func factExtractionWithoutPackageStartsAndDreamsWithoutAFaultWhileOn() async throws {
        let (kit, handle) = try await openTestEstate()
        defer { Task { try? await kit.close(handle) } }
        try await kit.provisionPreference(.factExtraction, .on, for: handle, now: Date())

        let resolutionLines = CapturedLines()
        let cycle = await StderrLogger.$lineObserver.withValue({ resolutionLines.append($0) }) {
            await AriaResident.resolveFactExtractionCycle(
                setting: .on, extractor: nil, kit: kit, handle: handle, secret: nil)
        }
        #expect(cycle == nil)
        #expect(resolutionLines.lines.count == 1)
        #expect(resolutionLines.lines.allSatisfy { $0.contains("no extractor is available, so signal 14 is inactive") })
        #expect(!resolutionLines.lines.contains { $0.contains("failed") })

        let dutyLines = CapturedLines()
        let report = try await StderrLogger.$lineObserver.withValue({ dutyLines.append($0) }) {
            try await AriaResident.runFactExtractionDutyCycle(kit: kit, handle: handle, now: Date())
        }
        #expect(report != nil)
        #expect(report?.jobsRun == 0)
        #expect(dutyLines.lines.isEmpty)
        #expect(try await kit.dutyDebt(.factExtraction, in: handle, now: estateOpenInstant) == 0)
        #expect(await kit.registeredFactExtractor(for: handle) == nil)
    }

    enum Event: Sendable {
        case enabled(Int), disabled, register, failClosed
    }

    struct ReconcileCase: Sendable, CustomStringConvertible {
        let description: String
        let startSetting: EstatePreferenceValue
        let startCycleResolved: Bool
        let startSignalRegistered: Bool
        let events: [Event]
        let notices: Int
        let factoryCalls: Int
    }

    // Rust twin: rust/tests/integration/fact_extraction_resolve_latch_tests.rs `fact_extraction_notice_once_per_unregistered_entry`.
    @Test("fact extraction without package prints the notice once per entry into the unregistered state", arguments: [
        ReconcileCase(description: "off start, repeated enabled ticks",
                      startSetting: .off, startCycleResolved: false, startSignalRegistered: false,
                      events: [.enabled(5)], notices: 1, factoryCalls: 1),
        ReconcileCase(description: "disable then re-enable",
                      startSetting: .off, startCycleResolved: false, startSignalRegistered: false,
                      events: [.enabled(5), .disabled, .enabled(5)], notices: 2, factoryCalls: 2),
        ReconcileCase(description: "registration then fail closed",
                      startSetting: .off, startCycleResolved: false, startSignalRegistered: false,
                      events: [.enabled(5), .register, .enabled(1), .failClosed, .enabled(5)],
                      notices: 2, factoryCalls: 2),
        ReconcileCase(description: "on start already resolved without a cycle",
                      startSetting: .on, startCycleResolved: false, startSignalRegistered: false,
                      events: [.enabled(5)], notices: 0, factoryCalls: 0),
        ReconcileCase(description: "on start cycle set, no registration, factory yields nothing",
                      startSetting: .on, startCycleResolved: true, startSignalRegistered: false,
                      events: [.enabled(5)], notices: 1, factoryCalls: 1),
        ReconcileCase(description: "on start registered default signals",
                      startSetting: .on, startCycleResolved: true, startSignalRegistered: true,
                      events: [.enabled(5)], notices: 0, factoryCalls: 0)
    ])
    func factExtractionNoticeOncePerUnregisteredEntry(_ scenario: ReconcileCase) async throws {
        let (kit, handle) = try await openTestEstate()
        defer { Task { try? await kit.close(handle) } }
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let name = FactExtractionSignal.signalName
        var ids: [String: SignalID] = [:]
        if scenario.startSignalRegistered {
            let vectorStore = try #require(await kit.registeredVectorStore(for: handle))
            ids = try await kit.registerDefaultStandingSignals(
                in: handle, vectorStore: vectorStore, factExtractionCycle: { _ in 0 }, now: now)
        }
        let startID = ids[name]
        if scenario.startSignalRegistered { #expect(startID != nil) }
        var latch = FactExtractionResolveLatch(
            startSetting: scenario.startSetting, startCycleResolved: scenario.startCycleResolved,
            startSignalRegistered: scenario.startSignalRegistered)
        let factoryCalls = FactoryCalls()
        let lines = CapturedLines()
        var makeSpecCalls = 0

        try await StderrLogger.$lineObserver.withValue({ lines.append($0) }) {
            for event in scenario.events {
                switch event {
                case .enabled(let count):
                    for _ in 0..<count {
                        try await latch.reconcile(enabled: true, ids: &ids, kit: kit, handle: handle, now: now) {
                            makeSpecCalls += 1
                            return await AriaResident.makeFactExtractionSpec(
                                factExtractorFactory: {
                                    await factoryCalls.increment()
                                    return nil
                                }, cadenceSeconds: 300, kit: kit, handle: handle, secret: nil)
                        }
                    }
                case .disabled:
                    try await latch.reconcile(enabled: false, ids: &ids, kit: kit, handle: handle, now: now) {
                        makeSpecCalls += 1
                        return await AriaResident.makeFactExtractionSpec(
                            factExtractorFactory: {
                                await factoryCalls.increment()
                                return nil
                            }, cadenceSeconds: 300, kit: kit, handle: handle, secret: nil)
                    }
                case .register:
                    ids[name] = try await kit.registerStandingSignal(
                        FactExtractionSignal.spec(factExtractionCycle: { _ in 0 }), in: handle, now: now)
                case .failClosed:
                    await AriaResident.failClosedPreferenceSignals(
                        names: [name], ids: &ids, kit: kit, handle: handle, now: now, secret: nil)
                    #expect(ids[name] == nil)
                }
            }
        }

        #expect(lines.lines.filter { $0.contains("no extractor is available, so signal 14 is inactive") }.count == scenario.notices)
        #expect(await factoryCalls.count == scenario.factoryCalls)
        if scenario.startSignalRegistered {
            #expect(makeSpecCalls == 0)
            #expect(lines.lines.isEmpty)
            #expect(ids[name] == startID)
        }
    }
}
