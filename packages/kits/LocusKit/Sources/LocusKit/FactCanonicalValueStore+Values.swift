import Foundation
import CryptoKit
import PersistenceKit
import SubstrateTypes

extension FactCanonicalValueStore {
    /// Whether `row`'s identity columns (every column `insert` writes besides
    /// the id and the payload) equal `value`'s fields, compared by bytes. A row
    /// whose columns disagree with its payload is skipped by `values` and is
    /// never rewritten by the upgrade or by template-fact re-projection.
    public static func identityColumnsMatch(_ row: StorageRow, _ value: KGFactCanonicalValue) -> Bool {
        // By bytes, to match the Rust port: `String ==` is Unicode equivalence,
        // which would match an NFD column against an NFC payload.
        func same(_ column: String, _ text: String) -> Bool {
            guard case .text(let stored)? = row[column] else { return false }
            return Array(stored.utf8) == Array(text.utf8)
        }
        let precisionMatches: Bool
        switch (row["temporal_precision"], value.temporalPrecision) {
        case (nil, nil), (.null?, nil): precisionMatches = true
        case (_, let precision?): precisionMatches = same("temporal_precision", precision.rawValue)
        default: precisionMatches = false
        }
        return same("catalog_id", value.catalogID) && same("shape_id", value.shapeID)
            && same("value_type", value.valueType.rawValue) && same("normalized_value", value.normalizedValue)
            && row["payload_version"] == .int(Int64(value.payloadVersion)) && precisionMatches
    }

    /// The stored canonical values of `factIDs`, keyed by the stored id. A row
    /// that is not a canonical value, or whose identity columns disagree with
    /// its payload, is skipped. A row in the snake_case encoding that
    /// `mootx01 upgrade` converts (`earlierRustPayloadValue`), with matching
    /// columns, throws `FactQueryError.unconvertedCanonicalPayload`; any other
    /// row in that encoding is skipped, since no upgrade would clear it.
    public static func values(factIDs: [String], rowStore: any RowStore) async throws
        -> [String: KGFactCanonicalValue] {
        guard !factIDs.isEmpty else { return [:] }
        let ids = Array(Set(factIDs)).sorted()
        let rows = try await rowStore.queryIn(table: "kg_fact_canonical_values",
            column: Column(table: "kg_fact_canonical_values", name: "fact_id"),
            values: ids.map(TypedValue.text))
        var result: [String: KGFactCanonicalValue] = [:]
        for row in rows {
            // SQLite reports JSON's physical BLOB storage when an existing
            // estate is reopened before this optional table is registered.
            // Decode and cross-check the same canonical contract in either case.
            let bytes: Data
            switch row["canonical_payload"] {
            case .json(let value)?, .blob(let value)?: bytes = value
            default: continue
            }
            guard case .text(let id)? = row["fact_id"] else { continue }
            if let value = decodePayload(bytes) {
                if identityColumnsMatch(row, value) { result[id] = value }
            } else if let value = earlierRustPayloadValue(bytes), identityColumnsMatch(row, value) {
                throw FactQueryError.unconvertedCanonicalPayload
            }
        }
        return result
    }
}
