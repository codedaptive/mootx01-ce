import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

/// The structured refusal a rollback test expects from the operation under test.
enum ExpectedRefusal {
    /// `drawerNotFound` for exactly this id.
    case drawerNotFound(id: String)
    /// `invalidContent` whose message contains `reason`.
    case invalidContent(reason: String)
    /// The predecessor audit's raw `StorageError.backendUnavailable` with this reason.
    case backendUnavailable(reason: String)
    /// `disciplineViolation` for a predecessor flip the state gate refused. `from` is the
    /// predecessor's raw belief state, `to` must be superseded, and the reason contains `reason`.
    case supersedeRefused(from: Int, reason: String)
}

@Suite("CascadeRollbackTests", .scratchDirectory)
struct CascadeRollbackTests {
    func storage(_ backend: String) -> any Storage {
        if backend == "InMemory" {
            return InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        }
        return TestStorage.sqlite(TestScratch.directory.appendingPathComponent("cascade-\(UUID()).sqlite"))
    }

    func frame(_ content: String, lineage: UUID? = nil) -> CaptureFrame {
        CaptureFrame(content: content, channel: .typed, room: "cascade-room",
                     latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "cascade-actor",
                     embeddingModelID: "minilm-v6", lineageID: lineage)
    }

    func setState(_ state: State, drawer: Drawer, storage: any Storage) async throws {
        let bitmap = (drawer.adjectiveBitmap & ~Int64(63)) | Int64(state.rawValue)
        _ = try await storage.rowStore.update(table: "drawers", values: ["adjectiveBitmap": .bitmap(bitmap)],
            where: .eq(Column(table: "drawers", name: "id"), .text(drawer.id)))
    }

    func assertRollback(_ estate: Estate, storage: any Storage, backend: String,
                                expected: ExpectedRefusal,
                                operation: () async throws -> Void) async throws {
        let drawers = try await estate.allDrawers().sorted { $0.id < $1.id }
        let tunnels = try await estate.allTunnels().sorted { $0.id < $1.id }
        let auditIDs = try await storage.auditLog.iterate(after: nil, rowID: nil, limit: 10_000).map(\.eventID)
        let auditCount = try await storage.auditLog.count()
        do {
            try await operation()
            Issue.record("\(backend): expected structured refusal")
        } catch let error as LocusKitError {
            switch expected {
            case .drawerNotFound(let id):
                #expect(error == .drawerNotFound(id: id))
            case .invalidContent(let reason):
                if case .invalidContent(let message) = error {
                    #expect(message.contains(reason), "\(backend): preserve gate reason, got \(message)")
                } else {
                    Issue.record("\(backend): expected invalidContent, got \(error)")
                }
            case .backendUnavailable:
                Issue.record("\(backend): expected raw StorageError.backendUnavailable, got \(error)")
            case .supersedeRefused(let from, let reason):
                if case .disciplineViolation(let gotFrom, let gotTo, let gotReason) = error {
                    #expect(gotFrom == from, "\(backend): predecessor raw state must be \(from), got \(gotFrom)")
                    #expect(gotTo == State.superseded.rawValue,
                            "\(backend): flip target must be superseded (\(State.superseded.rawValue)), got \(gotTo)")
                    #expect(gotReason.contains(reason), "\(backend): preserve gate reason, got \(gotReason)")
                } else {
                    Issue.record("\(backend): expected disciplineViolation, got \(error)")
                }
            }
        } catch let error as StorageError {
            if case .backendUnavailable(let reason) = expected {
                #expect(error == .backendUnavailable(reason: reason))
            } else {
                Issue.record("\(backend): expected a LocusKitError refusal, got \(error)")
            }
        }
        let afterDrawers = try await estate.allDrawers().sorted { $0.id < $1.id }
        let afterTunnels = try await estate.allTunnels().sorted { $0.id < $1.id }
        let afterAuditCount = try await storage.auditLog.count()
        #expect(try await storage.auditLog.iterate(after: nil, rowID: nil, limit: 10_000).map(\.eventID) == auditIDs,
                "\(backend): sealed audit identities must not change")
        #expect(afterDrawers == drawers,
                "\(backend): drawers \(drawers.count) -> \(afterDrawers.count); snapshot must not change")
        #expect(afterTunnels == tunnels,
                "\(backend): tunnels \(tunnels.count) -> \(afterTunnels.count); snapshot must not change")
        #expect(afterAuditCount == auditCount,
                "\(backend): audits \(auditCount) -> \(afterAuditCount); snapshot must not change")
    }
}
