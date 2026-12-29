import CorpusKit
import CryptoKit
import Foundation
import PersistenceKit
import SubstrateML
import Synchronization

/// Scoped PPMI ownership. Counts use the existing TEXT-keyed provider counts
/// and reference tables; currentness is a single counts checkpoint row.
/// GeniusLocusKit creates the scoped payload table (`payloadSchemaDeclaration`);
/// each store opens that declaration on its own storage instance with
/// `openExisting` before its first payload read or write, and reports a payload
/// table that is absent or incomplete as `WingLexiconError.unavailable`. A
/// successful registration is remembered for the store instance and later
/// payload reads and writes skip the open; concurrent first callers may each
/// run it, and the open is idempotent.
public actor WingLexiconStore {
    public static let payloadSchemaDeclaration = SchemaDeclaration(
        kitID: "CorpusKitWingLexicon", version: 1,
        tables: [TableDeclaration(name: "corpus_wing_lexicon_payload", columns: [
            .text("model_id", nullable: false), .text("generation", nullable: false),
            .text("term", nullable: false), .blob("payload", nullable: false)
        ], primaryKey: ["model_id", "generation", "term"])],
        indices: [], migrations: [])

    struct Checkpoint: Codable {
        var generation: String?
        var membershipRevision: String
        var dirty: Bool
        var reason: String?
        var pairs: [String: [String: UInt64]]
    }
    static let currentVersion = "wing-lexicon-current-v1"
    /// Every checkpoint decode goes through here so the cost guard can count it.
    static func decodeCheckpoint(_ bytes: Data) throws -> Checkpoint {
        WingLexiconDecodeProbe.current?.record()
        return try JSONDecoder().decode(Checkpoint.self, from: bytes)
    }
    /// Canonical blob bytes, identical to the Rust encoder: keys sorted by
    /// UTF-8 bytes, absent optionals omitted, slashes unescaped. Readers in
    /// both ports accept any key order and either form of an absent optional.
    private static func encodeCheckpoint(_ state: Checkpoint) throws -> Data {
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys, .withoutEscapingSlashes]
        return try encoder.encode(state)
    }
    let storage: any Storage
    let counts: CorpusProviderCountsStore
    /// Set after the first successful open of `payloadSchemaDeclaration` on
    /// `storage`; a refused open leaves it unset, so the next payload access
    /// tries again. Held in memory for this instance only: a declaration
    /// registers per storage instance, so a new store (or a new storage
    /// instance) opens it again.
    private var payloadDeclared = false

    public init(storage: any Storage) {
        self.storage = storage
        counts = CorpusProviderCountsStore(storage: storage)
    }

    /// Opens the payload declaration on this store's storage instance before a
    /// payload row is touched, until one open succeeds. `openExisting` creates
    /// nothing: the table is GeniusLocusKit's to create, so a refusal (absent or
    /// incomplete table) becomes `WingLexiconError.unavailable`. The actor is
    /// reentrant across the `await`, so concurrent first callers may each run
    /// the open; it is idempotent.
    func openPayloadDeclaration() async throws {
        guard !payloadDeclared else { return }
        do {
            try await storage.openExisting(schema: Self.payloadSchemaDeclaration)
        } catch {
            throw WingLexiconError.unavailable
        }
        payloadDeclared = true
    }

    public static func modelID(wingID: String) throws -> String {
        guard let uuid = UUID(uuidString: wingID) else { throw WingLexiconError.invalidWingID }
        return ScopedModelID(model: "ppmi-v1", scope: .wing(uuid.uuidString.lowercased())).rawValue
    }

    func current(_ modelID: String) async throws -> (Checkpoint, PersistedCounts?) {
        let row = try await counts.load(modelID: modelID, modelVersion: Self.currentVersion)
        guard let row else {
            return (Checkpoint(generation: nil, membershipRevision: "", dirty: false,
                               reason: "missing", pairs: [:]), nil)
        }
        guard let state = try? Self.decodeCheckpoint(row.counts) else {
            throw WingLexiconError.corruptPayload
        }
        return (state, row)
    }

    func save(_ state: Checkpoint, modelID: String, covered: Int, now: Date,
                      into rowStore: any RowStore) async throws {
        let bytes = try Self.encodeCheckpoint(state)
        let row = PersistedCounts(modelID: modelID, modelVersion: Self.currentVersion,
            counts: bytes, documentCount: covered, vocabSize: state.pairs.count, updatedAt: now)
        try await counts.upsert(row, into: rowStore)
    }

    static func admitted(_ document: WingLexiconDocument) -> Bool {
        !document.id.isEmpty && !document.digest.isEmpty &&
        (document.rawState & 0x3f) <= 3 &&
        (document.rawSensitivity == 0 || document.rawSensitivity == 16)
    }
}
