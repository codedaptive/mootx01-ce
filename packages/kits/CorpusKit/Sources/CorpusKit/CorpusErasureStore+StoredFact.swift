import Foundation
import PersistenceKit
import SubstrateTypes

extension CorpusErasureStore {
    static func storedFact(_ row: StorageRow) throws -> (sourceID: String, stamp: HLC) {
        guard case let .text(source)? = row["source_id"] else {
            throw StorageError.backendUnavailable(reason: "corpus_erasures: unreadable stored source")
        }
        let stamp = try storedStamp(row)
        let key: UUID?
        switch row["id"] {
        case .uuid(let id)?: key = id
        case .text(let text)?: key = canonicalUUID(text)
        default: key = nil
        }
        guard key == erasureUUID(for: source, stamp: stamp) else {
            throw StorageError.backendUnavailable(reason: "corpus_erasures: stored fact key does not match its source and stamp")
        }
        return (source, stamp)
    }

    static func storedStamp(_ row: StorageRow) throws -> HLC {
        guard let stamp = fullWidthStamp(row.values) else {
            throw StorageError.backendUnavailable(reason: "corpus_erasures: unreadable stored stamp")
        }
        return stamp
    }

    static func fullWidthStamp(_ values: [String: TypedValue]) -> HLC? {
        guard case let .int(physical)? = values["physical_time"],
              case let .int(logical)? = values["logical_count"],
              case let .int(node)? = values["node_id"],
              let logical32 = Int32(exactly: logical), let node32 = Int32(exactly: node) else { return nil }
        return HLC(physicalTime: physical, logicalCount: logical32, nodeID: node32)
    }

    static func keyPredicate(_ key: UUID, table: String = tableName) -> StoragePredicate {
        .eq(Column(table: table, name: "id"), .uuid(key))
    }

    /// Only canonical hyphenated UUID text, accepting either letter case.
    static func canonicalUUID(_ text: String) -> UUID? {
        let utf8 = Array(text.utf8)
        guard utf8.count == 36 else { return nil }
        for (index, byte) in utf8.enumerated() {
            switch index {
            case 8, 13, 18, 23:
                guard byte == UInt8(ascii: "-") else { return nil }
            default:
                let isHex = (UInt8(ascii: "0")...UInt8(ascii: "9")).contains(byte)
                    || (UInt8(ascii: "a")...UInt8(ascii: "f")).contains(byte)
                    || (UInt8(ascii: "A")...UInt8(ascii: "F")).contains(byte)
                guard isHex else { return nil }
            }
        }
        return UUID(uuidString: text)
    }
}
