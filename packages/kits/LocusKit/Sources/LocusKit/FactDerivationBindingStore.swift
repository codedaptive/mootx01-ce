import Foundation
import CryptoKit
import PersistenceKit

public enum FactDerivationBindingStore {
    public static let schemaDeclaration = SchemaDeclaration(kitID: "LocusKitFactDerivations", version: 1, tables: [
        TableDeclaration(name: "fact_derivation_bindings", columns: [
            .text("id"), .text("result_id"), .text("source_revision_digest"), .text("work_key_digest"),
            .int("content_kind")
        ], primaryKey: ["id"])
    ], indices: [IndexDeclaration(name: "idx_fact_derivation_result", table: "fact_derivation_bindings",
                              columns: ["result_id"])])

    /// Whether this estate carries the binding protocol: the per-kit ledger,
    /// then the binding table in the catalog, then a registered format of 1.11
    /// or later. This entry point supplies no source; branch 3 reads the GLK
    /// format ledger and, when registered, the format table directly. The
    /// source-taking overload gets branch 3 from the source. A current-format
    /// estate with a missing binding table must still fail its read.
    public static func hasProtocolSchema(storage: any Storage) async throws -> Bool {
        try await hasProtocolSchema(storage: storage, acceptanceSource: nil)
    }

    /// Probes the per-kit ledger, then the binding table, then the estate format.
    /// With a source, branch 3 comes from it and LocusKit reads neither GLK table
    /// nor the `GLKEstateFormat` ledger. With none, branch 3 reads the format
    /// ledger and, when registered, the format table. Lookup and source errors
    /// propagate.
    public static func hasProtocolSchema(storage: any Storage,
        acceptanceSource: (any FactDerivationAcceptanceSource)?) async throws -> Bool {
        if try await storage.currentSchemaVersion(for: schemaDeclaration.kitID) > 0 { return true }
        // Composite hydration installs component tables under its own schema
        // namespace, so a per-kit version of 0 does not mean the protocol is
        // absent: the backend catalog says whether the binding table is there,
        // which keeps transferred, unaccepted facts hidden. Only absence is
        // `false`; a failed lookup is thrown, never read as "no protocol".
        if try await storage.tableExists("fact_derivation_bindings") { return true }
        if let acceptanceSource {
            return try await acceptanceSource.carriesBindingProtocolByEstateFormat()
        }
        guard try await storage.currentSchemaVersion(for: "GLKEstateFormat") > 0 else { return false }
        let rows = try await storage.rowStore.query(table: "glk_estate_format",
            where: .eq(Column(table: "glk_estate_format", name: "id"), .text("estate-format")),
            orderBy: [], limit: 1, offset: nil)
        guard let row = rows.first, case let .int(major)? = row["major"],
              case let .int(minor)? = row["minor"] else {
            throw StorageError.invalidQuery(detail: "registered estate format is missing or malformed")
        }
        return major > 1 || (major == 1 && minor >= 11)
    }
    /// Writes the binding row for each fact and marks the fact with its result.
    /// Canonical values are written by `DrawerStore.publishExtractedFacts`.
    public static func publish(context: FactDerivationPublicationContext, facts: [KGFact], source: FactDerivationSourceGuard,
                               rowStore: any RowStore) async throws {
        guard source.contentKind == context.expectedContentKind else {
            throw FactDerivationBindingError.sourceChanged
        }
        for fact in facts {
            guard fact.sourceDrawerID == source.sourceID,
                  fact.sourceDigest == digest(source.content),
                  !context.resultID.isEmpty, !context.sourceRevisionDigest.isEmpty,
                  !context.workKeyDigest.isEmpty else { throw FactDerivationBindingError.sourceChanged }
            let values: [String: TypedValue] = [
                "id": .text(fact.id), "result_id": .text(context.resultID),
                "source_revision_digest": .text(context.sourceRevisionDigest),
                "work_key_digest": .text(context.workKeyDigest),
                "content_kind": .int(Int64(context.expectedContentKind))
            ]
            _ = try await rowStore.upsert(table: "fact_derivation_bindings", values: values, conflictColumns: ["id"])
            // Same source-guarded publication transaction as the fact and binding.
            let marked = try await rowStore.update(table: "kg_facts",
                values: ["derivation_result_id": .text(context.resultID)],
                where: .eq(Column(table: "kg_facts", name: "id"), .text(fact.id)))
            guard marked == 1 else { throw FactDerivationBindingError.sourceChanged }
        }
    }

    static func digest(_ text: String) -> String {
        SHA256.hash(data: Data(text.utf8)).map { String(format: "%02x", $0) }.joined()
    }
}
