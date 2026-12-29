import Foundation
import Testing
import FactExtractionKit

/// Mirror of the Rust conformance test; both ports read the same vectors.
@Suite struct FactTemplateLibraryErrorTextConformanceTests {
    struct Row: Decodable {
        let `case`: String
        let text: String
        let message: String?, template: String?, field: String?, slot: String?, predicate: String?
        let version: Int?, versions: [Int]?, bit: Int?, templates: [String]?
        let recorded_bit: Int?, library_bit: Int?
        let recorded_template: String?, library_template: String?
    }

    static func vector() throws -> [Row] {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Conformance/template_library_error_text_v1.json")
        return try JSONDecoder().decode([Row].self, from: Data(contentsOf: url))
    }

    static func error(_ row: Row) throws -> FactTemplateLibraryError {
        switch row.case {
        case "invalidLibrary": return .invalidLibrary(try #require(row.message))
        case "mixedSchemaVersions": return .mixedSchemaVersions(versions: try #require(row.versions))
        case "unsupportedSchemaVersion":
            return .unsupportedSchemaVersion(template: try #require(row.template), version: try #require(row.version))
        case "shapeFields": return .shapeFields(template: try #require(row.template))
        case "shapeRequired": return .shapeRequired(template: try #require(row.template))
        case "fixedField": return .fixedField(template: try #require(row.template), field: try #require(row.field))
        case "slotMap": return .slotMap(template: try #require(row.template), slot: try #require(row.slot))
        case "invalidBit": return .invalidBit(template: try #require(row.template), bit: try #require(row.bit))
        case "duplicateBit": return .duplicateBit(bit: try #require(row.bit), templates: try #require(row.templates))
        case "reassignedBit":
            return .reassignedBit(template: try #require(row.template), recordedBit: try #require(row.recorded_bit),
                                  libraryBit: try #require(row.library_bit))
        case "bitHeldByAnotherTemplate":
            return .bitHeldByAnotherTemplate(bit: try #require(row.bit), recordedTemplate: try #require(row.recorded_template),
                                             libraryTemplate: try #require(row.library_template))
        case "projectionMissing": return .projectionMissing(template: try #require(row.template))
        case "projectionField": return .projectionField(template: try #require(row.template), field: try #require(row.field))
        case "projectionPredicate":
            return .projectionPredicate(template: try #require(row.template), predicate: try #require(row.predicate))
        case "projectionGuarantee": return .projectionGuarantee(template: try #require(row.template))
        default: throw FactTemplateLibraryError.invalidLibrary("unknown vector case: \(row.case)")
        }
    }

    @Test func descriptionMatchesSharedVectors() throws {
        for (index, row) in try Self.vector().enumerated() {
            let actual = String(describing: try Self.error(row))
            #expect(Array(actual.utf8) == Array(row.text.utf8), "row \(index): \(row.case); actual: \(actual); expected: \(row.text)")
        }
    }

    @Test func sharedVectorCoverage() throws {
        let rows = try Self.vector()
        #expect(Set(rows.map(\.case)) == Set([
            "invalidLibrary", "mixedSchemaVersions", "unsupportedSchemaVersion", "shapeFields", "shapeRequired",
            "fixedField", "slotMap", "invalidBit", "duplicateBit", "reassignedBit", "bitHeldByAnotherTemplate",
            "projectionMissing", "projectionField", "projectionPredicate", "projectionGuarantee",
        ]))
    }
}
