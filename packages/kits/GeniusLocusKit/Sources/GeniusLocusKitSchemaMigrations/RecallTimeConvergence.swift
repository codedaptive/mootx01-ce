import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations

/// Converges `recall_trace.recalledAt` to its one text form,
/// `YYYY-MM-DDTHH:MM:SS.fffZ`, the form `ISO8601.string(from:)` writes for a
/// `Date` (LOCUSKIT_SPEC I-7). Estates can hold rows in the whole-second form
/// `YYYY-MM-DDTHH:MM:SSZ`. The window reads compare the column as TEXT, and
/// `...:00Z` sorts after every `...:00.fffZ` of its second, so such a row
/// behaves as if recalled at the end of its second: a window ending at that
/// second's start leaves it out, and a prune cutoff inside that second keeps
/// it.
///
/// The pass reads the column as the stored text: the caller hands it a
/// SQLite storage opened without the LocusKit schema, so the reader decodes
/// no column as a timestamp. (A schema-opened storage decodes the
/// column, and one stored text the reader refuses, PERSISTENCEKIT_SPEC I-3,
/// would fail the whole query and so the step on every rerun.) It selects
/// candidates with `LIKE '____-__-__T__:__:__Z'` (twenty characters; SQLite's
/// LIKE ignores ASCII case and `_` matches any character, so this is a
/// superset of the whole-second shape and never matches the
/// twenty-four-character millisecond form), parses each text with
/// `ISO8601.date(from:)`, and writes each one that parses back by primary key
/// as `.timestamp`, which the SQLite writer prints in the millisecond form. A
/// text the reader refuses (a lowercase `t`/`z`, hour 24, not a date) is left
/// as it is and counted `unreadable`; no writer produces one. Nothing else on
/// the row changes. A second pass rewrites nothing. A row-store update writes
/// no audit record.
///
/// SQLite only. PostgreSQL stores the column as a native TIMESTAMPTZ, which
/// has no text form, and its fixes are forward-only (no historical repair);
/// the in-memory backend holds no estate across an upgrade. On either the
/// pass reports nothing done.
///
/// Not a format capsule: a peer running an earlier build can still write a
/// whole-second row after this device converged, so `mootx01 upgrade` runs
/// the pass on every invocation.
public enum RecallTimeConvergence {
    static let table = "recall_trace"
    static let column = "recalledAt"
    /// `_` matches exactly one character (and LIKE ignores ASCII case), so this
    /// matches every twenty-character text of the whole-second shape, refused
    /// spellings included, and never the twenty-four-character millisecond
    /// form.
    static let wholeSecondShape = "____-__-__T__:__:__Z"

    public static func run(
        storage: any Storage, admission: SchemaUpgradeAdmission?
    ) async throws -> RecallTimeConvergenceReport {
        _ = try requireSchemaUpgradeAdmission(admission)
        var report = RecallTimeConvergenceReport()
        guard case .sqlite = storage.configuration.backend else { return report }
        guard try await storage.currentSchemaVersion(for: LocusKitSchema.kitID) > 0 else { return report }
        report.examined = try await storage.rowStore.count(table: table, where: nil)
        let stale = try await storage.rowStore.query(
            table: table, where: .like(Column(table: table, name: column), wholeSecondShape))
        for row in stale {
            guard case .text(let id)? = row["id"] else {
                throw RecallTimeConvergenceError.rowWithoutTextID(row.values.description)
            }
            if case .timestamp? = row[column] { throw RecallTimeConvergenceError.schemaOpenedStorage }
            guard case .text(let text)? = row[column], let instant = ISO8601.date(from: text) else {
                report.unreadable += 1
                continue
            }
            _ = try await storage.rowStore.update(
                table: table, values: [column: .timestamp(instant)],
                where: .eq(Column(table: table, name: "id"), .text(id)))
            report.rewritten += 1
        }
        return report
    }
}
