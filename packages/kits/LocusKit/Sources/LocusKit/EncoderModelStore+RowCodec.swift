import Foundation
import PersistenceKit
import SubstrateTypes

extension EncoderModelStore {

    // MARK: - Helpers

    static func validate(_ spec: EncoderModelRow) throws {
        func require(_ ok: Bool, _ what: String) throws {
            if !ok { throw LocusKitError.invalidContent("EncoderModelRow: \(what)") }
        }
        try require(!spec.modelID.isEmpty, "modelID must not be empty")
        try require(!spec.modelVersion.isEmpty, "modelVersion must not be empty")
        try require(spec.dim > 0, "dim must be positive")
        try require(spec.windowWords > 0, "windowWords must be positive")
        try require(spec.overlapDivisor >= 1, "overlapDivisor must be >= 1")
        try require(spec.maxSpans >= 1, "maxSpans must be >= 1")
        try require(spec.maxSequence > 0, "maxSequence must be positive")
    }

    static func spec(from row: StorageRow) throws -> EncoderModelRow {
        func text(_ key: String) throws -> String {
            guard case let .text(v) = row[key] ?? .null else {
                throw LocusKitError.corruptStoredValue(table: "encoder_models", column: key, storedText: "(null)")
            }
            return v
        }
        func int(_ key: String) throws -> Int {
            guard case let .int(v) = row[key] ?? .null else {
                throw LocusKitError.corruptStoredValue(table: "encoder_models", column: key, storedText: "(null)")
            }
            return Int(v)
        }
        let poolingText = try text("pooling")
        guard let pooling = Pooling(rawValue: poolingText) else {
            throw LocusKitError.corruptStoredValue(table: "encoder_models", column: "pooling", storedText: poolingText)
        }
        return EncoderModelRow(
            modelID: try text("model_id"),
            modelVersion: try text("model_version"),
            dim: try int("dim"),
            queryPrefix: try text("query_prefix"),
            docPrefix: try text("doc_prefix"),
            pooling: pooling,
            tokenizerHash: try text("tokenizer_hash"),
            windowWords: try int("window_words"),
            overlapDivisor: try int("overlap_divisor"),
            maxSpans: try int("max_spans"),
            maxSequence: try int("max_sequence"),
            stateBitmap: Int64(try int("is_active"))
        )
    }
}
