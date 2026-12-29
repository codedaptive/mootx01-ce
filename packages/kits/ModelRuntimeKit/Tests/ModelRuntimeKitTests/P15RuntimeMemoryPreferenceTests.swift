import Foundation
import Testing
@testable import ModelRuntimeKit
private struct P15NoLoad: ModelRuntimeBackendFactory {
    func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend {
        throw RuntimeFailure.unavailableBackend
    }
}
@Suite("P15 process budget")
struct P15RuntimeMemoryPreferenceTests {
    @Test func memoryPreferenceRoundTripsAndRefusesNonPositive() throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: directory) }
        #expect(try RuntimeMemoryPreference.read(directory: directory) == nil)
        for bytes: Int64 in [0, -1] {
            let missing = directory.appendingPathComponent("invalid-\(bytes)")
            #expect(throws: RuntimeFailure.resourceDenied) { try RuntimeMemoryPreference.write(bytes: bytes, directory: missing) }
            #expect(!FileManager.default.fileExists(atPath: missing.path))
            #expect(!FileManager.default.fileExists(atPath: missing.appendingPathComponent(RuntimeMemoryPreference.fileName).path))
        }
        try RuntimeMemoryPreference.write(bytes: 123, directory: directory)
        #expect(try RuntimeMemoryPreference.read(directory: directory) == 123)
        let file = directory.appendingPathComponent(RuntimeMemoryPreference.fileName)
        for text in ["123\n", "123"] {
            try Data(text.utf8).write(to: file)
            #expect(try RuntimeMemoryPreference.read(directory: directory) == 123)
        }
    }

    @Test func aNonPositiveSavedPreferenceIsRefused() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let file = directory.appendingPathComponent(RuntimeMemoryPreference.fileName)
        for text in ["0", "-5"] {
            try Data(text.utf8).write(to: file)
            #expect(throws: RuntimeFailure.resourceDenied) { try RuntimeMemoryPreference.read(directory: directory) }
        }
        try Data("0".utf8).write(to: file)
        let manager = ModelRuntimeManager(limitBytes: 1_000, hostPolicy: .inline, factory: P15NoLoad())
        await #expect(throws: RuntimeFailure.resourceDenied) {
            try await RuntimeMemoryPreference.apply(directory: directory, manager: manager)
        }
        #expect(await manager.memoryBudgetBytes() == 1_000)
    }

    @Test func applyingTheMemoryPreferenceSetsTheBudget() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: directory) }
        let manager = ModelRuntimeManager(limitBytes: 1_000, hostPolicy: .inline, factory: P15NoLoad())
        try await RuntimeMemoryPreference.apply(directory: directory, manager: manager)
        #expect(await manager.memoryBudgetBytes() == 1_000)
        try RuntimeMemoryPreference.write(bytes: 800, directory: directory)
        try await RuntimeMemoryPreference.apply(directory: directory, manager: manager)
        #expect(await manager.memoryBudgetBytes() == 800)
        try await manager.registerExternalAllocation(ExternalRuntimeAllocation(id: "test", ownerID: "p15", estimatedPeakBytes: 600))
        try RuntimeMemoryPreference.write(bytes: 599, directory: directory)
        await #expect(throws: RuntimeFailure.resourceDenied) {
            try await RuntimeMemoryPreference.apply(directory: directory, manager: manager)
        }
        #expect(await manager.memoryBudgetBytes() == 800)
        await manager.releaseExternalAllocation(id: "test")
    }

    @Test func explicitBudgetCannotRevokeAccountedMemory() async throws {
        let manager = ModelRuntimeManager(limitBytes: 4_294_967_296, hostPolicy: .inline, factory: P15NoLoad())
        #expect(await manager.memoryBudgetBytes() == 4_294_967_296)
        let allocation = ExternalRuntimeAllocation(id: "test", ownerID: "p15", estimatedPeakBytes: 5_000_000_000)
        do { try await manager.registerExternalAllocation(allocation); Issue.record("default must deny") }
        catch let error as RuntimeFailure { #expect(error == .resourceDenied) }
        try await manager.setMemoryBudget(bytes: 8_000_000_000)
        try await manager.registerExternalAllocation(allocation)
        do { try await manager.setMemoryBudget(bytes: 4_294_967_296); Issue.record("cannot revoke active bytes") }
        catch let error as RuntimeFailure { #expect(error == .resourceDenied) }
        #expect(await manager.memoryBudgetBytes() == 8_000_000_000)
        await manager.releaseExternalAllocation(id: "test")
        try await manager.setMemoryBudget(bytes: 4_294_967_296)
    }
}
