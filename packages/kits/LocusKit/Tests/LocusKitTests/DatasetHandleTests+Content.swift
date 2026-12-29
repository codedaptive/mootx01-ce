import Foundation
import SubstrateTypes
import Testing
@testable import LocusKit

extension DatasetHandleTests {
    // MARK: - DatasetHandleContent encode / decode

    @Test("DatasetHandleContent round-trips through JSON without data loss")
    func contentRoundTrip() throws {
        let id = UUID()
        let original = DatasetHandleContent(
            datasetId:         id,
            columns:           [DatasetColumnSummary(name: "ts", dataType: "REAL")],
            rowCount:          99,
            sourceDescription: "fixture",
            tableSignature:    nil,
            columnSignatures:  nil
        )
        let json   = try original.encode()
        let decoded = try DatasetHandleContent.decode(from: json)
        #expect(decoded == original)
    }

    @Test("DatasetHandleContent JSON keys are camelCase to match Rust serde")
    func contentJsonKeys() throws {
        // Pins camelCase keys: the Rust port's serde output must match them byte for byte.
        let content = DatasetHandleContent(
            datasetId:         UUID(),
            columns:           [],
            rowCount:          0,
            sourceDescription: "",
            tableSignature:    nil,
            columnSignatures:  nil
        )
        let json = try content.encode()
        #expect(json.contains("\"datasetId\""),        "expected 'datasetId' key in: \(json)")
        #expect(json.contains("\"rowCount\""),         "expected 'rowCount' key in: \(json)")
        #expect(json.contains("\"sourceDescription\""), "expected 'sourceDescription' key in: \(json)")
        #expect(json.contains("\"columns\""),          "expected 'columns' key in: \(json)")
    }

    @Test("DatasetColumnSummary serialises 'dataType' in camelCase")
    func columnSummaryDataTypeKey() throws {
        let col = DatasetColumnSummary(name: "age", dataType: "INTEGER")
        let content = DatasetHandleContent(
            datasetId:         UUID(),
            columns:           [col],
            rowCount:          0,
            sourceDescription: "",
            tableSignature:    nil,
            columnSignatures:  nil
        )
        let json = try content.encode()
        #expect(json.contains("\"dataType\""),     "expected camelCase 'dataType' key")
        #expect(!json.contains("\"data_type\""),   "unexpected snake_case 'data_type' key")
    }

    @Test("DatasetHandleContent decode rejects malformed JSON with invalidContent error")
    func contentDecodeBadJson() {
        #expect(throws: LocusKitError.self) {
            try DatasetHandleContent.decode(from: "not json at all")
        }
    }

    @Test("datasetHandleEmbeddingModelID sentinel is non-empty")
    func sentinelModelIDNonEmpty() {
        #expect(!datasetHandleEmbeddingModelID.isEmpty)
        #expect(datasetHandleEmbeddingModelID == "dataset-handle")
    }
}
