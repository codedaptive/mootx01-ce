import Foundation
import LocusKit
import PersistenceKit
import SubstrateKernel

extension DatasetSignatureComputer {
    // MARK: Column signature preimage

    /// Build the byte preimage for one tier-2 column signature.
    ///
    /// Format (big-endian integers throughout):
    ///
    ///   [0x11]                      1 byte  — domain tag (column signature)
    ///   u32 BE name_len             4 bytes
    ///   name UTF-8                  name_len bytes
    ///   u32 BE type_len             4 bytes
    ///   type UTF-8                  type_len bytes
    ///   i64 BE count                8 bytes — ColumnStats.count
    ///   i64 BE distinct_count       8 bytes — ColumnStats.distinctCount
    ///   i64 BE null_count           8 bytes — ColumnStats.nullCount
    ///   canonical_value_bytes(min)  variable
    ///   canonical_value_bytes(max)  variable
    ///   u32 BE top_k_actual         4 bytes — actual top-K entries (≤ K=20)
    ///   for each top-K entry (sorted by canonical value bytes asc):
    ///     canonical_value_bytes     variable — the value
    ///     u64 BE occurrence_count   8 bytes — frequency in sampledRows
    ///
    /// Top-K entries are sorted by canonical byte representation ascending
    /// (not by frequency) so the preimage is independent of hash-map iteration
    /// order and produces identical bytes on every run.
    static func columnSignaturePreimage(
        name: String,
        dataType: String,
        stats: ColumnStats,
        topKValues: [(value: TypedValue, count: UInt64)]
    ) -> [UInt8] {
        var out = [UInt8]()
        // Domain tag: 0x11 distinguishes column from table (0x10) preimages.
        out.append(0x11)
        appendLengthPrefixedUTF8(&out, name)
        appendLengthPrefixedUTF8(&out, dataType)
        appendI64BE(&out, stats.count)
        appendI64BE(&out, stats.distinctCount)
        appendI64BE(&out, stats.nullCount)
        out += canonicalValueBytes(stats.min)
        out += canonicalValueBytes(stats.max)
        // Sort top-K entries by canonical byte representation ascending for
        // determinism. Frequency order is intentionally discarded here so the
        // preimage is stable regardless of hash-map or sort instability.
        let sorted = topKValues.sorted { a, b in
            canonicalValueBytes(a.value).lexicographicallyPrecedes(
                canonicalValueBytes(b.value)
            )
        }
        appendU32BE(&out, UInt32(sorted.count))
        for entry in sorted {
            out += canonicalValueBytes(entry.value)
            appendU64BE(&out, entry.count)
        }
        return out
    }
}
