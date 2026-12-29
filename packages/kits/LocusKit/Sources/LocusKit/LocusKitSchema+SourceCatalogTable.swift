import Foundation
import SubstrateML
import PersistenceKit

extension LocusKitSchema {
    // MARK: - source_catalog
    //
    // SourceCatalogEntry persistence per arch spec §7.8.2. The durable,
    // queryable record of an external source from which references are
    // learned — the `source` slot of the grounding-driven `learn` verb.
    // The learn verb derives every LearnedReference's genuine lattice
    // anchor from the matching catalog entry (never a sentinel), so the
    // anchor lives here as the same four columns every anchored noun uses
    // (udcCode TEXT NOT NULL DEFAULT '' + udcFacets + wikidataQID +
    // wikidataQidsSecondary; addSourceCatalogEntry rejects an empty
    // anchor). `kind` is the SourceKind raw (Int). `handle` is the
    // source's own canonical locator, indexed for the learn verb's
    // source-resolution probe.
    static let sourceCatalogTable = TableDeclaration(
        name: "source_catalog",
        columns: [
            .text("id"),
            .int("kind"),
            .text("handle"),
            .text("addedBy"),
            .timestamp("firstSeen"),
            ColumnDeclaration(name: "udcCode", type: .text,
                              nullable: false, defaultValue: .text("")),
            .text("udcFacets", nullable: true),
            .text("wikidataQID", nullable: true),
            .text("wikidataQidsSecondary", nullable: true),
            .json("ext", nullable: true)
        ],
        primaryKey: ["id"]
    )
}
