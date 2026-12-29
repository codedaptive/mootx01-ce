import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import VaultKit

@Suite("Palace import fact pass")
struct ImportTailPalaceFactPassTests: ImportTailFactPassEstate {
    @Test("a palace import replies before its fact pass")
    func palaceImportRepliesBeforeFactPass() async throws {
        let gate = ImportTailFactGate()
        let (kit, handle) = try await estateWithAnOwedFact {
            ImportTailHookStorage(base: $0, beforeProjectedQuery: { table, predicate, columns in
                do { try await failFactPassQuery(table, predicate, columns) }
                catch is InjectedFactPassFailure { try await gate.hold() }
            })
        }
        defer { Task { await gate.release(); try? await kit.close(handle) } }

        let report = try await PalaceBridge(kit: kit).importPalace(
            at: PalaceImportTestSupport.fixturePalaceURL, into: handle, now: Self.now)
        #expect(report.drawersWritten == 7)
        #expect(report.tunnelsCreated == 2)
        #expect(report.drawersUpdated == 0)
        #expect(report.itemsSkipped == 0)
        let deadline = Date().addingTimeInterval(10)
        while !(await gate.reached) && Date() < deadline {
            try await Task.sleep(for: .milliseconds(100))
        }
        #expect(await gate.reached)
        let owedWhileHeld = try await factLanePending(kit, handle)
        #expect(owedWhileHeld == 1)
        #expect(try await kit.readDiaryEntries(in: handle, agentName: VaultBridge.receiptAgentName, now: Self.now)
            .filter { $0.entry.contains("\"operation\":\"palace-bridge-import\"") }.count == 1)
        await gate.release()
        let finish = Date().addingTimeInterval(60)
        while Date() < finish, try await factLanePending(kit, handle) > 0 {
            try await Task.sleep(for: .milliseconds(100))
        }
        #expect(try await factLanePending(kit, handle) == 0)
    }

    @Test("a palace import queues its drawers before it replies")
    func palaceImportQueuesDrawers() async throws {
        let (kit, handle) = try await provisionPalaceEncodeEstate()
        defer { Task { try? await kit.close(handle) } }
        let bridge = PalaceBridge(kit: kit)
        let first = try await bridge.importPalace(at: PalaceImportTestSupport.fixturePalaceURL, into: handle, now: Self.now)
        #expect(first.enqueuedForEncode == 7)
        let second = try await bridge.importPalace(at: PalaceImportTestSupport.fixturePalaceURL, into: handle, now: Self.now)
        #expect(second.enqueuedForEncode == 0)
    }

    @Test("a palace import retry queues drawers written before an abort")
    func palaceImportRetryQueuesDrawersAfterAbort() async throws {
        let (kit, handle) = try await provisionPalaceEncodeEstate()
        defer { Task { try? await kit.close(handle) } }

        do {
            _ = try await PalaceBridge(
                kit: kit, limits: MemPalaceImportLimits(maxImportRows: 39)
            ).importPalace(at: PalaceImportTestSupport.fixturePalaceURL, into: handle, now: Self.now)
            Issue.record("expected the row cap to abort this palace import")
        } catch {
            #expect("\(error)".contains("maxImportRows"))
        }
        #expect(try await kit.recall(
            handle, RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured, limit: 20),
            now: Self.now).count > 0)

        let bridge = PalaceBridge(kit: kit)
        let retry = try await bridge.importPalace(at: PalaceImportTestSupport.fixturePalaceURL, into: handle, now: Self.now)
        #expect(retry.enqueuedForEncode == 7)
        let clean = try await bridge.importPalace(at: PalaceImportTestSupport.fixturePalaceURL, into: handle, now: Self.now)
        #expect(clean.enqueuedForEncode == 0)
    }

    @Test("a palace import whose detached fact pass fails files its receipt and leaves facts owed")
    func palaceImportFactPassFailureKeepsReceipt() async throws {
        let gate = ImportTailFactGate()
        let (kit, handle) = try await estateWithAnOwedFact {
            ImportTailHookStorage(base: $0, beforeProjectedQuery: { table, predicate, columns in
                do { try await failFactPassQuery(table, predicate, columns) }
                catch is InjectedFactPassFailure {
                    await gate.signal()
                    throw InjectedFactPassFailure()
                }
            })
        }
        defer { Task { try? await kit.close(handle) } }
        do {
            let report = try await PalaceBridge(kit: kit).importPalace(
                at: PalaceImportTestSupport.fixturePalaceURL, into: handle, now: Self.now)
            #expect(report.drawersWritten == 7)
        } catch {
            Issue.record("palace import must return despite a detached fact pass failure: \(error)")
        }
        let deadline = Date().addingTimeInterval(60)
        while !(await gate.reached) && Date() < deadline {
            try await Task.sleep(for: .milliseconds(100))
        }
        #expect(await gate.reached)
        let owedAfterFailure = try await factLanePending(kit, handle)
        #expect(owedAfterFailure == 1)
        #expect(try await kit.readDiaryEntries(in: handle, agentName: VaultBridge.receiptAgentName, now: Self.now)
            .filter { $0.entry.contains("\"operation\":\"palace-bridge-import\"") }.count == 1)
        #expect(try await kit.recall(
            handle, RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured, limit: 1),
            now: Self.now).count > 0)
    }

    @Test("an aborted palace import leaves owed facts unpaid")
    func abortedPalaceImportLeavesOwedFactsUnpaid() async throws {
        let (kit, handle) = try await estateWithAnOwedFact()
        defer { Task { try? await kit.close(handle) } }

        do {
            _ = try await PalaceBridge(
                kit: kit, limits: MemPalaceImportLimits(maxImportRows: 39)
            ).importPalace(at: PalaceImportTestSupport.fixturePalaceURL, into: handle, now: Self.now)
            Issue.record("expected the row cap to abort this palace import")
        } catch {
            #expect("\(error)".contains("maxImportRows"))
        }

        #expect(try await factLanePending(kit, handle) == 1,
                "an aborted import leaves the owed fact unpaid")
    }
}
