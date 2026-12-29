import Foundation
import PersistenceKit

extension FactExtractorModelStore {
    /// The recorded table in a decoded `ext` object; absent reads as empty.
    static func templateBits(in ext: [String: Any]) throws -> [String: Int] {
        guard let recorded = ext[templateBitsKey] else { return [:] }
        guard let table = recorded as? [String: Int] else {
            throw LocusKitError.invalidContent("fact_extractor_models ext template_bits is not a template-to-bit object")
        }
        return table
    }

    /// Decodes `ext` as a JSON object; NULL reads as empty. The column is
    /// declared JSON, and SQLite hands JSON back as bytes or text.
    static func extObject(_ value: TypedValue?) throws -> [String: Any] {
        let data: Data
        switch value ?? .null {
        case .null: return [:]
        case .json(let bytes), .blob(let bytes): data = bytes
        case .text(let text): data = Data(text.utf8)
        default: throw LocusKitError.invalidContent("fact_extractor_models ext is not JSON")
        }
        guard let object = try JSONSerialization.jsonObject(with: data) as? [String: Any] else {
            throw LocusKitError.invalidContent("fact_extractor_models ext is not a JSON object")
        }
        return object
    }

    static func clearExtractionDebt(in rowStore: any RowStore) async throws -> Int {
        let carriers = try await rowStore.query(
            table: "drawers",
            where: .bitmaskAll(Column(table: "drawers", name: "operationalBitmap"),
                               mask: DrawerFeatureFlags.factsExtracted.rawValue),
            orderBy: [], limit: nil, offset: nil, columns: ["id", "operationalBitmap"])
        var cleared = 0
        for carrier in carriers {
            guard case let .text(id) = carrier["id"] ?? .null else { continue }
            let bitmap = storedBitmapValue(carrier["operationalBitmap"])
            cleared += try await rowStore.update(
                table: "drawers",
                values: ["operationalBitmap": .bitmap(
                    bitmap & ~(DrawerFeatureFlags.factsExtracted.rawValue
                               | DrawerFeatureFlags.factsRejected.rawValue))],
                where: .eq(Column(table: "drawers", name: "id"), .text(id))) // id-binding: stored-row key; row read by activation
        }
        return cleared
    }

    static func validate(_ row: FactExtractorModelRow) throws {
        let required = [row.recipeID, row.providerID, row.modelID, row.modelVersion,
                        row.schemaVersion, row.extractorKind]
        guard required.allSatisfy({ !$0.isEmpty }),
              row.maximumInputCharacters > 0, row.maximumFactsPerSource > 0 else {
            throw LocusKitError.invalidContent("invalid FactExtractorModelRow")
        }
    }

    static func row(from row: StorageRow) throws -> FactExtractorModelRow {
        func text(_ key: String) throws -> String {
            guard case let .text(value) = row[key] ?? .null else {
                throw LocusKitError.corruptStoredValue(
                    table: "fact_extractor_models", column: key, storedText: "(null)")
            }
            return value
        }
        func int(_ key: String) throws -> Int {
            guard case let .int(value) = row[key] ?? .null else {
                throw LocusKitError.corruptStoredValue(
                    table: "fact_extractor_models", column: key, storedText: "(null)")
            }
            return Int(value)
        }
        return FactExtractorModelRow(
            recipeID: try text("recipe_id"), providerID: try text("provider_id"),
            modelID: try text("model_id"), modelVersion: try text("model_version"),
            schemaVersion: try text("schema_version"), extractorKind: try text("extractor_kind"),
            maximumInputCharacters: try int("maximum_input_characters"),
            maximumFactsPerSource: try int("maximum_facts_per_source"),
            stateBitmap: Int64(try int("is_active")))
    }
}
