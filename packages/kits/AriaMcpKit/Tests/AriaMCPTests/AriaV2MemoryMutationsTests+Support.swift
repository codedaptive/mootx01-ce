import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
import Testing
@testable import AriaMCP

func makeMemoryTestEstate(
    ownerIdentifier: String, now: Date,
    storage: any Storage = InMemoryStorage(configuration: .init(estateID: UUID(), backend: .inMemory))
) async throws -> (kit: GeniusLocusKit, handle: EstateHandle, reopen: @Sendable () async throws -> EstateHandle) {
    let kit = GeniusLocusKit()
    let owner = OwnerCredentials(ownerIdentifier: ownerIdentifier)
    let keys = InMemoryEstateIdentityKeyStore()
    _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
    let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: keys, now: now)
    return (kit, handle, {
        try await kit.close(handle)
        let reopened = try await kit.open(storage: storage, owner: owner, identityKeyStore: keys, now: now)
        try #require(reopened.estateUUID == handle.estateUUID)
        return reopened
    })
}

extension MemoryToolAdapterDefectsTests {
    func makeWriteFailureHarness() async throws -> (GeniusLocusKit, EstateHandle, ToolDispatcher, WriteFaultStorage.Failure) {
        let storage = WriteFaultStorage()
        let (kit, handle, _) = try await makeMemoryTestEstate(
            ownerIdentifier: "memory-tool-defects-tests", now: Self.fixtureCaptureInstant, storage: storage)
        return (kit, handle, ToolDispatcher(kit: kit, handle: handle, environment: ["MOOTX01_MEMORY_TOOL": "1"]), storage.failure)
    }
}

struct WriteFaultStorage: Storage {
    private let base = InMemoryStorage(configuration: .init(estateID: UUID(), backend: .inMemory))
    let failure = Failure()

    var configuration: EstateConfiguration { base.configuration }
    var rowStore: any RowStore { base.rowStore }
    var blobStore: any BlobStore { base.blobStore }
    var auditLog: any AuditLog { base.auditLog }
    var observer: any StorageObserver { base.observer }
    var datasetStore: any DatasetStore { base.datasetStore }
    var encryptionPending: Bool { base.encryptionPending }

    func open(schema: SchemaDeclaration) async throws { try await base.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await base.openExisting(schema: schema) }
    func openExistingForUpgrade(schema: SchemaDeclaration) async throws {
        try await base.openExistingForUpgrade(schema: schema)
    }
    func tableExists(_ name: String) async throws -> Bool { try await base.tableExists(name) }
    func auditTableExists() async throws -> Bool { try await base.auditTableExists() }
    func hasNoTables() async throws -> Bool { try await base.hasNoTables() }
    func databaseHasUserTables() async throws -> Bool { try await base.databaseHasUserTables() }
    func schemaLadderBase() -> SchemaLadderBase? { base.schemaLadderBase() }
    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion {
        try await base.schemaLedgerVersion(for: kitID)
    }
    func close() async { await base.close() }

    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        try await failure.throwIfArmed(isolation: isolation)
        return try await base.transaction(isolation: isolation, block)
    }

    func withBulkWrites<T: Sendable>(_ body: @Sendable () async throws -> T) async throws -> T {
        try await base.withBulkWrites(body)
    }

    func withDeferredCheckpoints<T: Sendable>(
        walPages: Int, _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await base.withDeferredCheckpoints(walPages: walPages, body)
    }

    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await base.captureInventorySnapshot(limits: limits)
    }

    func currentSchemaVersion() async throws -> Int { try await base.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await base.currentSchemaVersion(for: kitID)
    }

    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await base.renameSchemaKit(from: oldKitID, to: newKitID)
    }

    func migrate(to schema: SchemaDeclaration) async throws { try await base.migrate(to: schema) }

    actor Failure {
        private var armed: (any Error)?
        private(set) var serializableThrowCount = 0

        func arm(
            from: Int = State.accepted.rawValue,
            to: Int = State.rejected.rawValue,
            reason: String = "illegal state transition: accepted --reject-->"
        ) {
            armed = LocusKitError.disciplineViolation(from: from, to: to, reason: reason)
        }

        func armStorageFailure() {
            armed = StorageError.backendError(underlying: "injected write failure")
        }

        func throwIfArmed(isolation: IsolationLevel) throws {
            guard case .serializable = isolation, let error = armed else { return }
            armed = nil
            serializableThrowCount += 1
            throw error
        }
    }
}

extension AriaV2MemoryMutationsTests {
    func makeFixture(exportableOnly: Bool = false, storage: (any Storage)? = nil) async throws -> (kit: GeniusLocusKit, handle: EstateHandle, service: AriaV2MemoryMutations) {
        let storage = storage ?? InMemoryStorage(configuration: .init(estateID: UUID(), backend: .inMemory))
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: .init(ownerIdentifier: "mutation-test"), identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixtureCaptureInstant)
        let context = AriaV2MemoryOperationContext(
            estateID: handle.estateUUID, callerID: "user", serverIdentity: "test-server",
            now: { Date(timeIntervalSince1970: 1_700_000_000) },
            exportableOnly: exportableOnly).actingAsTrustedUser(AriaV2TrustedUser())
        return (kit, handle, .init(kit: kit, handle: handle, context: context))
    }

    func frame(content: String) -> CaptureFrame {
        .init(content: content, channel: .typed, room: "Inbox", latticeAnchor: .udc("004"),
              addedBy: "test", embeddingModelID: "test-model", exportability: .public_, wing: "Memory")
    }

    func data(_ result: JSONValue) -> [String: JSONValue]? {
        result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue
    }

    /// Extract content[0].text from a dispatch result.
    func contentText(_ result: JSONValue) -> String? {
        result.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue
    }
}
