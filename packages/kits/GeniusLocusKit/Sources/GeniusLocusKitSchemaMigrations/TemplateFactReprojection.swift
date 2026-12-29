import FactExtractionKit
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit

/// Re-projects stored template facts from the template payload they keep
/// (CONTRACT C15, contract 2.0.0 C1b): the triple is data in the template
/// library, so a new library changes the stored subject, predicate and object.
///
/// For every `kg_fact_canonical_values` row whose canonical value carries a
/// template payload, a payload whose fields are v3 names (some key is not a
/// field of the installed template) is first converted to v4 fields through
/// the installed template's `slot_map`, `fixed` map and extras
/// (`FactTemplateDefinition.convertedFields`); a payload already in v4 fields is kept. The installed
/// library's projection (`FactTemplateProjection.canonical(payload:library:)`)
/// of that payload then gives the subject, predicate, object, shape and
/// normalised value. A changed fact is rewritten in one transaction:
/// `kg_facts` subject, predicate, object and `searchProjection` (rebuilt with
/// no aliases, as template facts carry none; the version token is unchanged,
/// so the search projection backfill would never repair it), operational
/// bit 14 cleared when an active fact's triple changed (its span vectors are
/// stale; a retired fact keeps it for the retired-fact sweep), and
/// the canonical row's shape, normalised value and canonical payload, whose
/// template payload carries the converted fields and the installed library's
/// digest (it holds that library's fields, and the storage guard checks
/// the digest against it). A payload only re-projected keeps its digest. The
/// payload's other keys (template, variant, parent, bit, provenance) are
/// kept. Fact ids, evidence
/// and the template mask are never touched, and derivation artifacts stay as
/// recorded history. A second pass rewrites nothing: a converted payload's
/// keys are all fields of its template, so it is not converted again.
///
/// Only facts whose derivation result is accepted in this estate
/// (`derivation_acceptance` names the fact's `derivation_result_id`) are
/// re-projected. A fact a peer synced ahead of its result is left as the
/// artifact recorded it, because the receiver accepts the result only while
/// the stored rows equal the artifact; the next upgrade after acceptance
/// re-projects it.
///
/// Not a format capsule: the installed library changes independently of the
/// estate format, so `mootx01 upgrade` runs this on every invocation that
/// resolves an installed selector package.
public enum TemplateFactReprojection {
    /// Rows read per page, in fact-id order.
    static let pageSize = 256

    package static func run(storage: any Storage, library: FactTemplateLibrary) async throws -> TemplateFactReprojectionReport {
        var report = TemplateFactReprojectionReport()
        let table = "kg_fact_canonical_values"
        var after: String?
        while true {
            let page = try await storage.rowStore.query(table: table,
                where: after.map { .gt(Column(table: table, name: "fact_id"), .text($0)) },
                orderBy: [OrderClause(column: Column(table: table, name: "fact_id"), direction: .ascending)],
                limit: pageSize, offset: nil)
            for row in page {
                guard case .text(let factID)? = row["fact_id"] else { continue }
                after = factID
                try await reproject(row: row, factID: factID, storage: storage, library: library, report: &report)
            }
            if page.count < pageSize { break }
        }
        return report
    }
}
