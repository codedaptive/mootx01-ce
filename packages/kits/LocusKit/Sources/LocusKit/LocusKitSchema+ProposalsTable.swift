import Foundation
import SubstrateML
import PersistenceKit

extension LocusKitSchema {
    // MARK: - proposals
    //
    // Proposal persistence per cookbook §2.4.
    // Three Int64 bitmap columns mirror the in-memory value type's
    // adjective / operational / provenance axes; `candidateState` is a
    // fourth bitmap carrying the proposed adjective set the proposal
    // would apply to its target if accepted (cookbook §10.7
    // candidate_state). The lattice anchor (cookbook §2.7 / I-16) is
    // stored as the same four columns drawers use — udcCode +
    // udcFacets + wikidataQID + wikidataQidsSecondary — with udcCode
    // TEXT NOT NULL DEFAULT ''; `addProposal` rejects an empty anchor
    // before insert. Same headroom convention as kg_facts.
    static let proposalsTable = TableDeclaration(
        name: "proposals",
        columns: [
            .text("id"),
            .text("targetRowID"),
            .text("justification", nullable: true),
            .bitmap("candidateState"),
            .bitmap("adjectiveBitmap"),
            .bitmap("operationalBitmap"),
            .bitmap("provenanceBitmap"),
            ColumnDeclaration(name: "udcCode", type: .text,
                              nullable: false, defaultValue: .text("")),
            .text("udcFacets", nullable: true),
            .text("wikidataQID", nullable: true),
            .text("wikidataQidsSecondary", nullable: true),
            .timestamp("filedAt"),
            .json("ext", nullable: true)
        ],
        primaryKey: ["id"],
        generatedColumns: [
            // (adjectiveBitmap & 0x3F), the state field. Proposals are
            // filtered by lifecycle state — pending while awaiting
            // confirmation vs accepted/rejected/withdrawn afterward —
            // via a filter on the cluster field; the
            // field extract is indexed here as on drawers and kg_facts.
            // Cookbook §2.3 6-bit field.
            GeneratedColumn(
                name: "g_state_cluster",
                type: .int,
                expression: .bitAnd(.column("adjectiveBitmap"), .literal(0x3F))
            )
        ]
    )
}
