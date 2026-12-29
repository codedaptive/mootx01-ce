import Foundation
import PersistenceKit

extension FactExtractorModelStore {
    /// Records the template-to-bit table of the library `recipeID` was
    /// activated with (ADR-037) in the row's `ext` column as
    /// `{"template_bits": {...}}`, keys sorted, preserving any other `ext`
    /// keys. The table is MERGED into what the row already recorded: a recipe
    /// re-activated with a library that dropped a template keeps that retired
    /// template's bit on record, so no later library can hand it to another
    /// template. A merge that would give a recorded template another bit, or
    /// a recorded bit to another template, fails. `upsert` and `activate` never
    /// write `ext`, so a record survives re-registration. Fails when the row is
    /// missing or a bit is outside 0–62.
    public func recordTemplateBits(recipeID: String, bits: [String: Int]) async throws {
        guard bits.values.allSatisfy({ (0...Self.maximumTemplateBit).contains($0) }) else {
            throw LocusKitError.invalidContent("template bit outside 0...\(Self.maximumTemplateBit)")
        }
        _ = try await storage.transaction(isolation: .serializable) { txn in
            let rows = try await txn.rowStore.query(
                table: "fact_extractor_models",
                where: .eq(Column(table: "fact_extractor_models", name: "recipe_id"), .text(recipeID)),
                orderBy: [], limit: 1, offset: nil, columns: ["recipe_id", "ext"])
            guard let row = rows.first else {
                throw LocusKitError.invalidContent("fact_extractor_models has no row for recipe_id \(recipeID)")
            }
            var ext = try Self.extObject(row["ext"])
            var merged = try Self.templateBits(in: ext)
            for (template, bit) in bits {
                if let recorded = merged[template], recorded != bit {
                    throw LocusKitError.invalidContent("template \(template) is recorded with bit \(recorded), not \(bit)")
                }
                if let holder = merged.first(where: { $0.value == bit && $0.key != template }) {
                    throw LocusKitError.invalidContent("template bit \(bit) is recorded for \(holder.key), not \(template)")
                }
                merged[template] = bit
            }
            ext[Self.templateBitsKey] = merged
            let data = try JSONSerialization.data(withJSONObject: ext, options: [.sortedKeys])
            return try await txn.rowStore.update(
                table: "fact_extractor_models", values: ["ext": .json(data)],
                where: .eq(Column(table: "fact_extractor_models", name: "recipe_id"), .text(recipeID)))
        }
    }

    /// The estate's record of template bits in use: the union of every row's
    /// recorded table. Rows with no record contribute nothing. Fails when two
    /// rows give one template different bits or one bit to two templates,
    /// which the activation check never records.
    public func recordedTemplateBits() async throws -> [String: Int] {
        let rows = try await storage.rowStore.query(
            table: "fact_extractor_models", where: .isTrue,
            orderBy: [OrderClause(column: Column(table: "fact_extractor_models", name: "recipe_id"), direction: .ascending)],
            limit: nil, offset: nil, columns: ["recipe_id", "ext"])
        var union: [String: Int] = [:]
        var holder: [Int: String] = [:]
        for row in rows {
            let table = try Self.templateBits(in: try Self.extObject(row["ext"]))
            for (template, bit) in table.sorted(by: { $0.key < $1.key }) {
                if let known = union[template], known != bit {
                    throw LocusKitError.invalidContent("recorded template bits disagree for \(template): \(known) and \(bit)")
                }
                if let owner = holder[bit], owner != template {
                    throw LocusKitError.invalidContent("recorded template bit \(bit) is held by \(owner) and \(template)")
                }
                union[template] = bit; holder[bit] = template
            }
        }
        return union
    }
}
