import FactExtractionKit
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Testing

// Shared setup for the TemplateFactReprojectionTests suite: the shared templates-v4 library, the
// stored facts, the fixture estate and its reader, the first-run report and the seeded bits.
// The corrected triples and the after-the-pass check are in TemplateFactReprojectionTestsSupport+Expectations.swift.

extension TemplateFactReprojectionTests {
    /// The 40 templates-v4 templates shared with FactExtractionKit's conformance vector.
    static func library() throws -> FactTemplateLibrary {
        let directory = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("FactExtractionKit/Tests/Conformance/template_projection_v2_templates")
        return try FactTemplateLibrary(directory: directory, digest: "template-projection-v2")
    }

    struct Stored {
        let id: String, template: String, fields: [String: String], subject: String, object: String
        /// The fact's derivation result; "accepted" has an acceptance row, "pending" has none.
        var result = "accepted"
        /// False for a canonical row whose `kg_facts` row is gone.
        var hasFactRow = true
    }

    static let stored = [
        Stored(id: "fact-decision", template: "decision",
               fields: ["topic": "the release", "decider": "Bob", "decision": "ship on Friday"],
               subject: "the release", object: "Bob"),
        Stored(id: "fact-metric", template: "metric",
               fields: ["subject": "the build", "measure": "duration", "value": "12 minutes"],
               subject: "the build", object: "duration"),
        Stored(id: "fact-project", template: "project_status",
               fields: ["project": "the parser", "status": "in review"],
               subject: "", object: "the parser"),
        Stored(id: "fact-purchase", template: "purchase",
               fields: ["buyer": "I", "item": "a bike", "price": "$300", "seller": "", "date_as_written": "", "recipient": ""],
               subject: "I", object: "$300"),
        Stored(id: "fact-reproject", template: "age", fields: ["subject": "Ann", "value": "34", "qualifier": ""],
               subject: "Ann", object: "stale"),
        Stored(id: "fact-assistant", template: "assistant_info",
               fields: ["object": "Email", "action": "Email suits detailed conversations."],
               subject: "Email", object: "Email suits detailed conversations."),
        Stored(id: "fact-retired", template: "retired_template", fields: ["subject": "Ann", "value": "x"],
               subject: "Ann", object: "x"),
        Stored(id: "fact-unprojectable", template: "issue", fields: ["cue": "a cue"], subject: "", object: "a cue"),
        Stored(id: "fact-orphan", template: "decision", fields: ["topic": "t", "decision": "d"],
               subject: "t", object: "d", hasFactRow: false),
        Stored(id: "fact-pending", template: "decision", fields: ["topic": "the launch", "decider": "Ann", "decision": "wait"],
               subject: "the launch", object: "Ann", result: "pending"),
    ]

    func estate(_ url: URL) async throws -> SQLiteStorage {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5)))
        _ = try await Estate.create(storage: storage, owner: owner, now: now)
        try await GeniusLocusKitSchema.openEstateLayout(on: storage)
        _ = try await storage.rowStore.insert(table: "derivation_acceptance", values: ["id": .text("acceptance-1"),
            "work_key_digest": .text("work-1"), "result_id": .text("accepted"), "result_digest": .text("digest-1"),
            "source_revision_digest": .text("revision-1"), "quality_rank": .int(1), "outcome": .text("completeWithResults")])
        let table = try #require(GeniusLocusKitSchema.replicationDeclaration.tables.first { $0.name == "kg_facts" })
        for fact in Self.stored {
            if fact.hasFactRow {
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
                for (key, value) in ["id": fact.id, "subject": fact.subject, "predicate": "other_fact", "object": fact.object,
                                     "evidenceQuote": fact.fields.values.sorted().joined(separator: " "),
                                     "searchProjection": FactSearchProjection.build(subject: fact.subject, predicate: "other_fact",
                                                                                    object: fact.object, aliases: []),
                                     "searchProjectionVersion": FactSearchProjection.version,
                                     "derivation_result_id": fact.result] {
                    values[key] = .text(value)
                }
                values["operationalBitmap"] = .bitmap(Self.seededOperational)
                _ = try await storage.rowStore.insert(table: "kg_facts", values: values)
            }
            let payload = try JSONDecoder().decode(KGFactTemplatePayload.self, from: JSONEncoder().encode(
                FactTemplatePayload(template: fact.template, variant: nil, parent: "P", fields: fact.fields,
                    conversationDate: nil, speaker: "user", sourceRowID: "source#0", libraryDigest: "switch-era", bit: 20)))
            try await FactCanonicalValueStore.insert(KGFactCanonicalValue(catalogID: FactShapeCatalog.catalogID,
                catalogDigest: FactShapeCatalog.digest, shapeID: "other", predicateID: "other_fact", valueType: .text,
                normalizedValue: fact.object, temporalPrecision: nil, assertionKind: .asserted, polarity: .positive,
                modality: .factual, attribution: "user", payloadVersion: 3, templatePayload: payload),
                factID: fact.id, rowStore: storage.rowStore)
        }
        return storage
    }

    func read(_ storage: any Storage) async throws -> [String: ([String: TypedValue]?, KGFactCanonicalValue)] {
        let values = try await FactCanonicalValueStore.values(factIDs: Self.stored.map(\.id), rowStore: storage.rowStore)
        var result: [String: ([String: TypedValue]?, KGFactCanonicalValue)] = [:]
        for fact in Self.stored {
            let row = try await storage.rowStore.query(table: "kg_facts",
                where: .eq(Column(table: "kg_facts", name: "id"), .text(fact.id)), orderBy: [], limit: 1, offset: nil).first
            result[fact.id] = (row?.values, try #require(values[fact.id]))
        }
        return result
    }

    static var expectedFirst: TemplateFactReprojectionReport {
        var report = TemplateFactReprojectionReport()
        report.examined = 10; report.rewritten = 5; report.converted = 4; report.unchanged = 1; report.missingTemplate = 1
        report.unprojectable = 1; report.missingFact = 1; report.awaitingAcceptance = 1
        return report
    }

    /// Every seeded fact's operational bitmap: a confidence band, bit 14
    /// (`factVectorsIndexed`, its span vectors exist) and bit 15
    /// (`isProvisional`). A rewritten triple clears bit 14 only; a fact left
    /// alone keeps all three.
    static let seededOperational: Int64 = (4 << 10) | KGFact.factVectorsIndexedFlag | KGFact.provisionalMask
}
