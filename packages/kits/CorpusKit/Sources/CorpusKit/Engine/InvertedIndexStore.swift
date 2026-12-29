import Foundation
import PersistenceKit

public actor InvertedIndexStore {
    public static let schemaDeclaration = SchemaDeclaration(
        kitID: "InvertedIndexStore",
        version: 1,
        tables: [
            TableDeclaration(
                name: "iix_termfreqs",
                columns: [
                    .text("term"),
                    .text("item_id"),
                    .int("freq")
                ],
                primaryKey: ["term", "item_id"]
            ),
            TableDeclaration(
                name: "iix_doclens",
                columns: [
                    .text("item_id"),
                    .int("length")
                ],
                primaryKey: ["item_id"]
            )
        ],
        indices: [
            IndexDeclaration(
                name: "idx_iix_tf_item",
                table: "iix_termfreqs",
                columns: ["item_id"]
            )
        ]
    )

    static let ledgerKey = "bm25"
    let residentMemoryLedger: ResidentMemoryLedger
    let ledgerOwner: String
    var counts: KeywordCorpusCounts?
    static let asideKey = "bm25-aside"
    var asideBytes: Int?
    var refusedToken: UInt64?
    var finishedSessions: UInt64 = 0
    var readPointPending = false
    var coldBuildDone = false
    var dropPending = false
    var rebuildSchedulers: [WeakRebuildScheduler] = []
    public internal(set) var residency: KeywordIndexResidency
    let storage: any Storage
    var resident: BM25ResidentIndex?
    var openWrites = 0
    var readPointHeld = false
    var heldWriters: [CheckedContinuation<Void, Never>] = []
    var zeroWritesWaiters: [CheckedContinuation<Void, Never>] = []
    var asideLog: BM25AsideLog?
    var asideToken: UInt64 = 0
    #if DEBUG
    var asideBuildHold: (@Sendable () async -> Void)?
    var heldAsideToken: UInt64?
    #endif

    public static func openForStorage(storage: any Storage) async throws -> InvertedIndexStore {
        try await CorpusSchemaGate.openCurrent(
            storage: storage, declarations: [schemaDeclaration], formerKitIDs: [])
        return try shared(storage: storage)
    }

    init(storage: any Storage, residentMemoryLedger: ResidentMemoryLedger = .shared) {
        self.storage = storage
        self.residentMemoryLedger = residentMemoryLedger
        ledgerOwner = "\(storage.configuration.estateID.uuidString)/\(UUID().uuidString)"
        residency = storage.configuration.residencyHint == .diskBacked ? .nonResident(.diskBacked) : .resident
    }

    deinit {
        residentMemoryLedger.releaseAll(owner: ledgerOwner)
    }
}
