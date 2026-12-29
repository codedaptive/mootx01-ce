import Foundation
import SubstrateML
import PersistenceKit

extension LocusKitSchema {
    // MARK: - associations
    //
    // Association persistence per cookbook §2.4.
    // The edge-shaped sibling of `tunnels`: source + target endpoints
    // (wing + room + optional drawer id), three Int64 bitmap columns, and
    // the soft-delete columns. Two differences from `tunnels`:
    // there is no `kind_id` (an association carries no typed-relationship
    // vocabulary — all semantics live in operationalBitmap, cookbook §2.4),
    // and the lattice anchor (cookbook §2.7 / I-16, anchored to the
    // lattice-midpoint of the endpoints) is stored as the same four columns
    // drawers and proposals use — udcCode TEXT NOT NULL DEFAULT '' +
    // udcFacets + wikidataQID + wikidataQidsSecondary; `addAssociation`
    // rejects an empty anchor before insert. Same headroom convention as
    // tunnels. No generated columns — like `tunnels`, the edge endpoints
    // (not a state cluster) are the indexed query paths.
    //
    // v10: unique constraint on the natural key
    // (sourceWing, sourceRoom, sourceDrawerId, targetWing, targetRoom,
    // targetDrawerId, label) prevents duplicate edges from accumulating.
    // `addAssociation` is INSERT-OR-IGNORE (swallows duplicateKey from
    // the constraint). SQLite treats NULL sourceDrawerId/targetDrawerId
    // as distinct values in the index, so the constraint is precise
    // for drawer-level associations (always produced by
    // VectorSimilaritySignal) and permissive for wing/room-level
    // associations (NULL drawer IDs, unusual case).
    static let associationsTable = TableDeclaration(
        name: "associations",
        columns: [
            .text("id"),
            .text("sourceWing"),
            .text("sourceRoom"),
            .text("sourceDrawerId", nullable: true),
            .text("targetWing"),
            .text("targetRoom"),
            .text("targetDrawerId", nullable: true),
            .text("label"),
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
        primaryKey: ["id"],
        uniqueConstraints: [
            // Natural-key uniqueness: one active edge per
            // (source endpoint, target endpoint, label) tuple.
            // Enforced for INSERT-OR-IGNORE semantics in
            // `addAssociation`.
            ["sourceWing", "sourceRoom", "sourceDrawerId",
             "targetWing", "targetRoom", "targetDrawerId", "label"]
        ]
    )
}
