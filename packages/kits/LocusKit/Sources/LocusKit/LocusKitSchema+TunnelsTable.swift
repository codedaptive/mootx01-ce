import Foundation
import SubstrateML
import PersistenceKit

extension LocusKitSchema {
    // MARK: - tunnels
    //
    // Bitmap headroom mirrors the drawer convention: adjectiveBitmap,
    // operationalBitmap, and provenanceBitmap each carry their
    // assigned low ranges with the high bits FREE. kind_id is the
    // typed TunnelKind vocabulary (default 1 = .references).
    static let tunnelsTable = TableDeclaration(
        name: "tunnels",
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
            ColumnDeclaration(name: "kind_id", type: .int,
                              nullable: false, defaultValue: .int(1)),
            .bitmap("adjectiveBitmap"),
            .bitmap("operationalBitmap"),
            .bitmap("provenanceBitmap"),
            // Fractional-index sibling ordering for .parent tunnels. REAL nullable; nil for
            // non-parent kinds.
            .float("order_key", nullable: true),
            .json("ext", nullable: true)
        ],
        primaryKey: ["id"]
    )
}
