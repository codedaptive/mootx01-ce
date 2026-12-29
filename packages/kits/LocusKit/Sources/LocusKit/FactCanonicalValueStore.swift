import Foundation
import CryptoKit
import PersistenceKit
import SubstrateTypes

/// Storage declaration for the typed value attached to a KGFact.
/// Predicate, assertion and evidence stay authoritative on `kg_facts`.
public enum FactCanonicalValueStore {
    public static let schemaDeclaration = SchemaDeclaration(kitID: "LocusKitCanonicalFactValues", version: 1, tables: [
        TableDeclaration(name: "kg_fact_canonical_values", columns: [
            .text("fact_id"), .text("catalog_id"), .text("shape_id"), .text("value_type"),
            .text("normalized_value"), .text("temporal_precision", nullable: true),
            .int("payload_version"), .json("canonical_payload")
        ], primaryKey: ["fact_id"])
    ], indices: [IndexDeclaration(name: "idx_kg_fact_canonical_catalog_shape",
                                  table: "kg_fact_canonical_values", columns: ["catalog_id", "shape_id"])])

    /// Called by the accepted-publication writer inside the existing fact transaction.
    public static func insert(_ value: KGFactCanonicalValue, factID: String,
                              rowStore: any RowStore) async throws {
        guard !factID.isEmpty, value.payloadVersion > 0,
              !value.catalogID.isEmpty, !value.shapeID.isEmpty, !value.predicateID.isEmpty else {
            throw FactQueryError.invalidQuery("canonical fact identity is incomplete")
        }
        let payload = try encodedPayload(value)
        let values: [String: TypedValue] = [
            "fact_id": .text(factID), "catalog_id": .text(value.catalogID),
            "shape_id": .text(value.shapeID), "value_type": .text(value.valueType.rawValue),
            "normalized_value": .text(value.normalizedValue),
            "temporal_precision": value.temporalPrecision.map { .text($0.rawValue) } ?? .null,
            "payload_version": .int(Int64(value.payloadVersion)), "canonical_payload": .json(payload)
        ]
        _ = try await rowStore.upsert(table: "kg_fact_canonical_values", values: values,
                                      conflictColumns: ["fact_id"])
    }

    /// The `canonical_payload` bytes of `value`: `JSONEncoder` with sorted
    /// keys and unescaped slashes. Both ports write exactly these bytes; the
    /// shared vector `Tests/Conformance/canonical_payload_v1.json` pins them.
    /// Throws for a template payload confidence outside [0, 1] (non-finite
    /// included), which `decodePayload` would never read back.
    public static func encodedPayload(_ value: KGFactCanonicalValue) throws -> Data {
        guard confidencesInRange(value) else {
            throw FactQueryError.invalidQuery("canonical fact confidence is outside [0, 1]")
        }
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys, .withoutEscapingSlashes]
        return try encoder.encode(value)
    }

    /// The deepest nesting a canonical payload may have. A value nests three
    /// levels (value, proof, span; or value, template payload, fields); bytes
    /// nested deeper are not a canonical value in either port, whatever keys
    /// they carry, so both decoders refuse the same payloads at the same depth.
    public static let maximumPayloadNesting = 8
}
