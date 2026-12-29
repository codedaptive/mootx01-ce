import Foundation
import SubstrateML
import PersistenceKit

extension LocusKitSchema {
    // MARK: - learned_references
    //
    // LearnedReference persistence per arch spec
    // §7.8.2, and cookbook §2.4/§2.7. The substrate the grounding-driven
    // `learn` verb writes to (learnedReference is the only noun accepting
    // learn). Mirrors `associations` structurally — a required lattice
    // anchor stored as the same four columns (udcCode TEXT NOT NULL
    // DEFAULT '' + udcFacets + wikidataQID + wikidataQidsSecondary;
    // `addLearnedReference` rejects an empty anchor before insert), three
    // Int64 bitmap columns, and the soft-delete columns. Two
    // content columns replace the edge endpoints: `sourceCatalogID` (the
    // SourceCatalogEntry reference, stored as an identifier the way
    // kg_facts stores sourceDrawerID) and `handle` (the reference URI).
    // No generated columns — the query paths are id, handle, source, and
    // the lattice anchor, not a state cluster. Same headroom convention.
    // The refresh_policy / drift_severity / mode / source operational
    // axes (cookbook §2.4) live in operationalBitmap, not as columns.
    static let learnedReferencesTable = TableDeclaration(
        name: "learned_references",
        columns: [
            .text("id"),
            .text("sourceCatalogID"),
            .text("handle"),
            .text("addedBy"),
            .timestamp("filedAt"),
            .timestamp("tombstonedAt", nullable: true),
            .text("removedByBatch", nullable: true),
            ColumnDeclaration(name: "udcCode", type: .text,
                              nullable: false, defaultValue: .text("")),
            .text("udcFacets", nullable: true),
            .text("wikidataQID", nullable: true),
            .text("wikidataQidsSecondary", nullable: true),
            .bitmap("adjectiveBitmap"),
            .bitmap("operationalBitmap"),
            .bitmap("provenanceBitmap"),
            .json("ext", nullable: true)
        ],
        primaryKey: ["id"]
    )
}
