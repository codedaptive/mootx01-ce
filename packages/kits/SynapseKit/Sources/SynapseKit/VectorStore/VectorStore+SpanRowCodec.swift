// VectorStore+SpanRowCodec.swift
// Span-set validation and the span row `ext` encoding.

import Foundation
import PersistenceKit

extension VectorStore {

    // MARK: - Helpers

    /// The serving-generation span rows of one item under one model.
    static func spanRowsPredicate(itemID: String, modelID: String, generation: Int64) -> StoragePredicate {
        .and([
            .eq(Column(table: "vectors", name: "item_id"), .text(itemID)),
            .eq(Column(table: "vectors", name: "model_id"), .text(modelID)),
            .eq(Column(table: "vectors", name: "kind"), .int(Int64(VectorKind.int8.rawValue))),
            .eq(Column(table: "vectors", name: "generation"), .int(generation)),
        ])
    }

    /// One dimension, non-empty vectors, finite scales, unique indexes,
    /// ordered word ranges.
    static func validateSpanSet(_ spans: [SpanVectorInput], itemID: String) throws {
        guard let first = spans.first else { return }
        let dim = first.int8.count
        guard dim > 0 else {
            throw SynapseKitError.invalidPayload("writeSpanVectors(\(itemID)): span vectors must not be empty")
        }
        var seen: Set<UInt32> = []
        for span in spans {
            guard span.int8.count == dim else {
                throw SynapseKitError.invalidPayload(
                    "writeSpanVectors(\(itemID)): span \(span.index) has dim \(span.int8.count), expected \(dim)")
            }
            // The int8 elements cannot be NaN; the scale is a float and a
            // non-finite one dequantises every element to non-finite (SPEC B-13g).
            guard span.scale.isFinite else {
                throw SynapseKitError.nonFiniteVector(
                    "writeSpanVectors(\(itemID)): span \(span.index) has scale \(span.scale)")
            }
            guard seen.insert(span.index).inserted else {
                throw SynapseKitError.invalidPayload("writeSpanVectors(\(itemID)): duplicate span index \(span.index)")
            }
            guard span.startWord >= 0, span.endWord >= span.startWord else {
                throw SynapseKitError.invalidPayload(
                    "writeSpanVectors(\(itemID)): span \(span.index) has word range [\(span.startWord), \(span.endWord))")
            }
        }
    }

    /// `{"cv":"…","e":N,"s":N}` with sorted keys and minimal JSON string
    /// escaping (quote, backslash, control characters as \u00XX).
    static func encodeSpanExt(start: Int, end: Int, contentVersion: String) -> String {
        var escaped = ""
        escaped.reserveCapacity(contentVersion.utf8.count)
        for scalar in contentVersion.unicodeScalars {
            switch scalar {
            case "\"": escaped += "\\\""
            case "\\": escaped += "\\\\"
            case _ where scalar.value < 0x20:
                escaped += String(format: "\\u%04x", scalar.value)
            default: escaped.unicodeScalars.append(scalar)
            }
        }
        return "{\"cv\":\"\(escaped)\",\"e\":\(end),\"s\":\(start)}"
    }

    /// Decode one `vectors` row into a span row; nil when malformed.
    static func spanRow(from row: StorageRow) -> SpanVectorRow? {
        guard case let .int(index) = row["vector_index"] ?? .null, index >= 0, index <= Int64(UInt32.max),
              case let .int(dim) = row["dim"] ?? .null, dim > 0,
              case let .blob(bytes) = row["payload"] ?? .null, bytes.count == Int(dim),
              case let .float(scale) = row["scale"] ?? .null,
              case let .text(ext) = row["ext"] ?? .null,
              let bounds = decodeSpanExt(ext) else {
            return nil
        }
        return SpanVectorRow(
            index: UInt32(index),
            int8: bytes.map { Int8(bitPattern: $0) },
            scale: Float(scale),
            startWord: bounds.start,
            endWord: bounds.end,
            contentVersion: bounds.contentVersion
        )
    }

    static func spanIndex(from row: StorageRow) -> UInt32? {
        guard case let .int(index) = row["vector_index"] ?? .null,
              index >= 0, index <= Int64(UInt32.max) else {
            return nil
        }
        return UInt32(index)
    }

    /// Parse the `ext` JSON object; key order is not assumed.
    static func decodeSpanExt(_ text: String) -> (start: Int, end: Int, contentVersion: String)? {
        guard let data = text.data(using: .utf8),
              let object = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              let start = (object["s"] as? NSNumber)?.intValue,
              let end = (object["e"] as? NSNumber)?.intValue,
              let contentVersion = object["cv"] as? String else {
            return nil
        }
        return (start, end, contentVersion)
    }
}
