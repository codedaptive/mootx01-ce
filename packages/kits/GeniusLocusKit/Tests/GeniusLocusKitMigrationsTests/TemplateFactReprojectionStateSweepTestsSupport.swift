import FactExtractionKit
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Testing

// Shared setup for the TemplateFactReprojectionStateSweepTests suite: the 64-raw SQLite estate,
// the fact-row reader, the Cluster A raws and the seeded operational bits.

extension TemplateFactReprojectionStateSweepTests {
    /// Cluster A: the only raws the pass treats as an active fact.
    static let activeRaws: Set<Int> = [0, 1, 2, 3]

    /// Operational bits as the template fixture seeds them: bit 14 set, so a
    /// clear is observable, plus the fixture's other bits.
    static let seededOperational: Int64 = (4 << 10) | KGFact.factVectorsIndexedFlag | KGFact.provisionalMask

    static func factID(_ raw: Int) -> String { "fact-sweep-\(raw)" }

    /// One fact per raw 0..<64 on one SQLite estate. Each row mirrors the
    /// template fixture's row shape: a `decision` payload at v3, a
    /// `kg_facts` row with the fixture's derivation result, and the raw under
    /// test in `adjectiveBitmap`.
    func estate(_ url: URL) async throws -> SQLiteStorage {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5)))
        _ = try await Estate.create(storage: storage, owner: owner, now: now)
        try await GeniusLocusKitSchema.openEstateLayout(on: storage)
        _ = try await storage.rowStore.insert(table: "derivation_acceptance", values: ["id": .text("acceptance-1"),
            "work_key_digest": .text("work-1"), "result_id": .text("accepted"), "result_digest": .text("digest-1"),
            "source_revision_digest": .text("revision-1"), "quality_rank": .int(1), "outcome": .text("completeWithResults")])
        let table = try #require(GeniusLocusKitSchema.replicationDeclaration.tables.first { $0.name == "kg_facts" })
        for raw in 0..<64 {
            let topic = "topic \(raw)", decider = "Decider \(raw)", decision = "ship \(raw)"
            let fields = ["topic": topic, "decider": decider, "decision": decision]
            var values: [String: TypedValue] = [:]
            for column in table.columns {
                if column.nullable { values[column.name] = .null }
                else if let value = column.defaultValue { values[column.name] = value }
                else {
                    switch column.type {
                    case .text: values[column.name] = .text("")
                    case .int: values[column.name] = .int(0)
                    case .bitmap: values[column.name] = .bitmap(0)
                    case .timestamp: values[column.name] = .timestamp(now)
                    case .float: values[column.name] = .float(0)
                    default: throw StorageError.invalidQuery(detail: "unexpected required fact field")
                    }
                }
            }
            for (key, value) in ["id": Self.factID(raw), "subject": topic, "predicate": "other_fact", "object": decider,
                                 "evidenceQuote": fields.values.sorted().joined(separator: " "),
                                 "searchProjection": FactSearchProjection.build(subject: topic, predicate: "other_fact",
                                                                                object: decider, aliases: []),
                                 "searchProjectionVersion": FactSearchProjection.version,
                                 "derivation_result_id": "accepted"] {
                values[key] = .text(value)
            }
            values["operationalBitmap"] = .bitmap(Self.seededOperational)
            // The state under test. The migration reads the raw from the stored
            // column, so this is the same bit pattern `Drawer`/`KGFact` store.
            values["adjectiveBitmap"] = .bitmap(Int64(raw))
            _ = try await storage.rowStore.insert(table: "kg_facts", values: values)
            let payload = try JSONDecoder().decode(KGFactTemplatePayload.self, from: JSONEncoder().encode(
                FactTemplatePayload(template: "decision", variant: nil, parent: "P", fields: fields,
                    conversationDate: nil, speaker: "user", sourceRowID: "source#\(raw)",
                    libraryDigest: "switch-era", bit: 20)))
            try await FactCanonicalValueStore.insert(KGFactCanonicalValue(catalogID: FactShapeCatalog.catalogID,
                catalogDigest: FactShapeCatalog.digest, shapeID: "other", predicateID: "other_fact", valueType: .text,
                normalizedValue: decider, temporalPrecision: nil, assertionKind: .asserted, polarity: .positive,
                modality: .factual, attribution: "user", payloadVersion: 3, templatePayload: payload),
                factID: Self.factID(raw), rowStore: storage.rowStore)
        }
        return storage
    }

    /// The stored fact row for `raw`.
    func row(_ storage: any Storage, raw: Int) async throws -> [String: TypedValue] {
        let found = try await storage.rowStore.query(table: "kg_facts",
            where: .eq(Column(table: "kg_facts", name: "id"), .text(Self.factID(raw))),
            orderBy: [], limit: 1, offset: nil).first
        return try #require(found).values
    }

    func int64(_ value: TypedValue?) -> Int64? {
        switch value {
        case .bitmap(let v)?, .int(let v)?: v
        default: nil
        }
    }
}
