import Foundation
import LocusKit
import PersistenceKit
import SubstrateKernel

extension DatasetSignatureComputer {
    // MARK: Table signature preimage

    /// Build the byte preimage for the tier-1 table signature.
    ///
    /// Format (big-endian integers throughout):
    ///
    ///   [0x10]                      1 byte  — domain tag (table signature)
    ///   u32 BE column_count         4 bytes — number of declared columns
    ///   for each column (sorted by name ascending):
    ///     u32 BE name_len           4 bytes
    ///     name UTF-8                name_len bytes
    ///     u32 BE type_len           4 bytes
    ///     type UTF-8                type_len bytes
    ///   u32 BE sample_row_count     4 bytes — actual number of sampled rows
    ///   for each sampled row (in argument order — caller supplies rows
    ///       in backend default / rowid-asc order):
    ///     u32 BE key_count          4 bytes — number of keys in this row
    ///     for each key (sorted ascending):
    ///       u32 BE key_len          4 bytes
    ///       key UTF-8               key_len bytes
    ///       canonical_value_bytes   variable — TypedValue encoding (see below)
    ///
    /// Columns are sorted by name ascending so the preimage is independent of
    /// schema declaration order. Row key-value pairs are also sorted by key
    /// ascending for the same reason (backend column order can vary).
    static func tableSignaturePreimage(
        columns: [DatasetColumnSummary],
        sampledRows: [StorageRow]
    ) -> [UInt8] {
        var out = [UInt8]()
        // Domain tag: 0x10 distinguishes from Merkle preimages (0x00–0x03).
        out.append(0x10)
        // Column schema: sort by name ascending for determinism.
        let sortedCols = columns.sorted { $0.name < $1.name }
        appendU32BE(&out, UInt32(sortedCols.count))
        for col in sortedCols {
            appendLengthPrefixedUTF8(&out, col.name)
            appendLengthPrefixedUTF8(&out, col.dataType)
        }
        appendU32BE(&out, UInt32(sampledRows.count))
        for row in sampledRows {
            let sortedKeys = row.values.keys.sorted()
            appendU32BE(&out, UInt32(sortedKeys.count))
            for key in sortedKeys {
                appendLengthPrefixedUTF8(&out, key)
                if let value = row[key] {
                    out += canonicalValueBytes(value)
                } else {
                    out += canonicalValueBytes(.null)
                }
            }
        }
        return out
    }
}
