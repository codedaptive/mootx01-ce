import Testing
import Foundation
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import VaultKit

private final class WithholdingRecorder: VaultAdapter, @unchecked Sendable {
    private let lock = NSLock()
    private var calls = 0
    var writeCount: Int { lock.withLock { calls } }

    func toIR(vaultURL: URL) throws -> [NoteIR] { [] }

    func fromIR(_ notes: [NoteIR], to vaultURL: URL) throws {
        lock.withLock { calls += 1 }
    }
}

/// A withholding adapter that keeps the withheld set of each write.
private final class WithheldSetRecorder: WithholdingVaultAdapter, @unchecked Sendable {
    private let lock = NSLock()
    private var sets: [Set<String>] = []
    var withheldSets: [Set<String>] { lock.withLock { sets } }

    func toIR(vaultURL: URL) throws -> [NoteIR] { [] }

    func fromIR(_ notes: [NoteIR], to vaultURL: URL) throws {
        try fromIR(notes, to: vaultURL, progress: nil, withholding: [])
    }

    func fromIR(_ notes: [NoteIR], to vaultURL: URL, progress: VaultProgress?, withholding: Set<String>) throws {
        lock.withLock { sets.append(withholding) }
    }
}

@Suite("VaultBridge withholding")
struct VaultBridgeWithholdingTests {
    @Test func unsupportedAdapterRejectsNonemptyWithholding() async throws {
        let (kit, handle) = try await openResidentTestEstate(ownerPrefix: "withholding-tests")
        let adapter = WithholdingRecorder()
        let bridge = VaultBridge(kit: kit, adapter: adapter)
        // The withholding guard refuses with the typed `.adapterError` case; the
        // message is not compared (a reworded refusal must not change the outcome).
        do {
            try await bridge.export(estate: handle, to: URL(fileURLWithPath: "/virtual/vault"),
                                    scope: .exportable, now: Date(timeIntervalSince1970: 1_700_000_000),
                                    progress: nil, withholdingPaths: ["held.md"])
            Issue.record("A non-empty withholding set through a non-withholding adapter must be refused")
        } catch let error as VaultKitError {
            guard case .adapterError = error else {
                Issue.record("Expected VaultKitError.adapterError, got \(error)")
                return
            }
        } catch {
            Issue.record("Expected VaultKitError.adapterError, not \(String(reflecting: type(of: error)))")
        }
        #expect(adapter.writeCount == 0)
        let receipts = try await kit.readDiaryEntries(
            in: handle, agentName: VaultBridge.receiptAgentName, now: Date(timeIntervalSince1970: 1_700_000_000))
        #expect(receipts.isEmpty)
    }

    @Test func unsupportedAdapterExportsWithEmptyWithholding() async throws {
        let (kit, handle) = try await openResidentTestEstate(ownerPrefix: "withholding-tests")
        let adapter = WithholdingRecorder()
        let bridge = VaultBridge(kit: kit, adapter: adapter)
        try await bridge.export(estate: handle, to: URL(fileURLWithPath: "/virtual/vault"),
                                scope: .exportable, now: Date(timeIntervalSince1970: 1_700_000_000),
                                progress: nil, withholdingPaths: [])
        #expect(adapter.writeCount == 1)
    }

    /// A withholding adapter leaves the paths the callback returns unwritten and
    /// unreported; a plain adapter is refused once the callback returns a path.
    @Test func observingWithholdsThePathsTheCallbackReturns() async throws {
        let (kit, handle) = try await openResidentTestEstate(ownerPrefix: "withholding-tests")
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        for body in ["# Kept\nKept body.", "# Held\nHeld body."] {
            _ = try await kit.capture(handle, CaptureFrame(
                content: body, channel: .typed, room: "conflicts", latticeAnchor: LatticeAnchor(udcCode: "000"),
                addedBy: "withholding-tests", embeddingModelID: "test-v1", exportability: .public_, wing: "gate"),
                now: now)
        }
        let adapter = WithheldSetRecorder()
        let report = try await VaultBridge(kit: kit, adapter: adapter).export(
            estate: handle, to: URL(fileURLWithPath: "/virtual/vault"), scope: .exportable, now: now,
            progress: nil, withholdingPaths: [], onProjection: { _ in ["gate/conflicts/held.md"] })
        #expect(adapter.withheldSets == [["gate/conflicts/held.md"]])
        #expect(report.notePaths == ["gate/conflicts/kept.md"])
        #expect(report.notesExported == 1)
        let plain = WithholdingRecorder()
        do {
            try await VaultBridge(kit: kit, adapter: plain).export(
                estate: handle, to: URL(fileURLWithPath: "/virtual/vault"), scope: .exportable, now: now,
                progress: nil, withholdingPaths: [], onProjection: { _ in ["gate/conflicts/held.md"] })
            Issue.record("A path returned by the callback through a non-withholding adapter must be refused")
        } catch let error as VaultKitError {
            guard case .adapterError = error else {
                Issue.record("Expected VaultKitError.adapterError, got \(error)")
                return
            }
        } catch {
            Issue.record("Expected VaultKitError.adapterError, not \(String(reflecting: type(of: error)))")
        }
        #expect(plain.writeCount == 0)
        let receipts = try await kit.readDiaryEntries(in: handle, agentName: VaultBridge.receiptAgentName, now: now)
        #expect(receipts.count == 1)
    }
}
