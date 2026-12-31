#if GLK_MIGRATION_V1_16_TO_V1_17
import Foundation
import GeniusLocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations

/// Offline 1.16→1.17, the grant wire-form hop: rewrites every row of
/// the grants table whose `scope_json` or `lifetime_json` holds a pre-1.17
/// form into the type-tagged form both ports now write and read, then stamps
/// 1.17 last, so an interrupted run retries the same idempotent pass. The
/// conversions are pinned by the `legacy` cases of
/// `Tests/Conformance/grant_wire_form_vectors.json`.
///
/// The two legacy forms:
/// - Swift's synthesized `Codable`: `{"wing":{"_0":"…"}}`,
///   `{"latticeSubtree":{"udcCode":"…"}}`, `{"singleRow":{"_0":"<UUID>"}}`,
///   `{"until":{"_0":<reference-date seconds>}}`, `{"permanent":{}}`, …
/// - Rust's type-tagged form, which differs from the new form only in the
///   `until` deadline: a number of Unix seconds instead of ISO-8601 text.
///
/// Signatures: the conversion changes no signed instant, so a grant that
/// verified before the hop verifies after it, and nothing is re-signed. The
/// signing token is built from the decoded values (SPEC I-9c), never from the JSON
/// text, and every instant a grant is issued with is already the millisecond
/// the store keeps (`Grant.storedInstant`). A legacy deadline is taken to its
/// millisecond by each writer's own rounding (Swift: the codec's
/// `ISO8601.epochMilliseconds`; Rust: `epoch_millis_from_secs`), which returns
/// a whole-millisecond instant unchanged, so the decoded deadline and its
/// token are the ones the issuer signed. A deadline its issuer did not take
/// to the millisecond (a grant written by hand, not through `issueGrant`)
/// moves to the nearest millisecond: its signed token no longer matches, so
/// federation refuses the grant (`invalidGrantSignature`). Access is never
/// widened.
///
/// A row the hop cannot convert (a column in neither form, or a legacy-shaped
/// column whose payload does not convert, such as a `singleRow` id that is no
/// UUID) is left untouched and reported by id in `Report.unreadableIDs`, so
/// `mootx01 upgrade` can name it; the read path refuses it.
/// Each rewrite is conditional on the row still holding the text that was
/// read, so a concurrent writer's row is never overwritten.
public enum GrantWireFormMigration {
    public enum Error: Swift.Error, Sendable, Equatable {
        case unsupportedFormat(EstateFormatVersion?)
    }

    /// What one run did.
    public struct Report: Sendable, Equatable {
        /// Rows rewritten from a legacy form.
        public let converted: Int
        /// The ids of the rows left untouched because a column converts to
        /// neither form, in table order.
        public let unreadableIDs: [String]
    }

    @discardableResult
    package static func run(
        storage: any Storage, admission: SchemaUpgradeAdmission?, now: Date
    ) async throws -> Report {
        let token = try requireSchemaUpgradeAdmission(admission)
        let format = EstateFormatStore(storage: storage)
        let found = try await format.readIfPresent()
        if found == .v1_17 { return Report(converted: 0, unreadableIDs: []) }
        guard found == .v1_16 else { throw Error.unsupportedFormat(found) }
        for grants in GeniusLocusKitSchema.componentDeclarations where grants.kitID == "GeniusLocusKit.grants" {
            try await migrateUnrecordedSchema(
                of: storage, to: grants, heldAt: grants.version - 1, admission: token)
        }
        _ = try await GrantStore(storage: storage)
        let table = "grants"
        var converted = 0
        var unreadableIDs: [String] = []
        for row in try await storage.rowStore.query(table: table, where: nil) {
            guard let id = row["id"],
                  case .text(let scopeText)? = row["scope_json"],
                  case .text(let lifetimeText)? = row["lifetime_json"],
                  let scope = convertedScope(scopeText),
                  let lifetime = convertedLifetime(lifetimeText) else {
                switch row["id"] {
                case .text(let text)?: unreadableIDs.append(text)
                case let other?: unreadableIDs.append("\(other)")
                case nil: unreadableIDs.append("<no id>")
                }
                continue
            }
            if scope == scopeText && lifetime == lifetimeText { continue }
            let written = try await storage.rowStore.update(
                table: table,
                values: ["scope_json": .text(scope), "lifetime_json": .text(lifetime)],
                where: .and([
                    .eq(Column(table: table, name: "id"), id), // id-binding: stored-row key
                    .eq(Column(table: table, name: "scope_json"), .text(scopeText)),
                    .eq(Column(table: table, name: "lifetime_json"), .text(lifetimeText)),
                ]))
            converted += written
        }
        try await format.stamp(.v1_17, now: now)
        return Report(converted: converted, unreadableIDs: unreadableIDs)
    }
}
#endif
