import Foundation
import IntellectusLib
import SubstrateTypes
import SubstrateLib
import SubstrateKernel
import PersistenceKit

extension BundleStore {

    // MARK: - Decode

    static func decodeChunk(_ row: StorageRow) -> Chunk? {
        // Decode against the PRIMITIVE TypedValue forms the SQLite backend returns on read.
        // SQLite has no native UUID type, so a UUID column reads back as .text; the InMemory
        // backend keeps .uuid. Decoding only the semantic form would drop every persisted
        // chunk on reopen. Mirrors LocusKit.DrawerStore's primitive-tolerant readers.
        guard let id = decodeRowUUID(row["id"]),
              case let .text(sourceID) = row["source_id"] ?? .null,
              case let .int(startOffset) = row["start_offset"] ?? .null,
              case let .int(length) = row["length"] ?? .null,
              case let .text(text) = row["text"] ?? .null,
              case let .int(physicalTime) = row["physical_time"] ?? .null,
              case let .int(logicalCount) = row["logical_count"] ?? .null,
              case let .int(nodeID) = row["node_id"] ?? .null,
              let logical32 = Int32(exactly: logicalCount),
              let node32 = Int32(exactly: nodeID) else {
            return nil
        }
        // The stamp is built from the full-width columns, which every backend returns as
        // .int. The packed `hlc` column keeps 40 bits of physical time, so it cannot rebuild
        // it. A row whose columns are missing or out of range is dropped, as for `id` above.
        let hlc = HLC(physicalTime: physicalTime, logicalCount: logical32, nodeID: node32)
        // metadata is a JSON column: `.json` on the InMemory backend, `.blob`
        // (the raw JSON bytes) on the SQLite backend. Accept both; absent or
        // unparseable metadata is an empty map, never a decode failure.
        var metadata: [String: String] = [:]
        switch row["metadata"] ?? .null {
        case let .json(data), let .blob(data):
            metadata = (try? JSONDecoder().decode([String: String].self, from: data)) ?? [:]
        default:
            break
        }
        return Chunk(
            id: id,
            sourceID: sourceID,
            startOffset: Int(startOffset),
            length: Int(length),
            text: text,
            hlc: hlc,
            metadata: metadata
        )
    }

    /// Decodes a UUID from a row column that may arrive as either `.uuid` (the
    /// InMemory backend preserves the inserted TypedValue) or `.text` (the
    /// SQLite backend, where a UUID column is physically TEXT and round-trips as
    /// a string). Returns nil for any other case or an unparseable string.
    static func decodeRowUUID(_ value: TypedValue?) -> UUID? {
        switch value ?? .null {
        case let .uuid(u): return u
        case let .text(s): return UUID(uuidString: s)
        default: return nil
        }
    }

    /// True for an absent column or a stored NULL.
    internal static func isNullValue(_ value: TypedValue?) -> Bool {
        value == nil || value == .null
    }
}
