import Foundation
import PersistenceKit
import SubstrateTypes

extension EncoderModelStore {

    /// Make `modelID` the one active row and clear bit 27 (`spanIndexed`)
    /// on every drawer that carries it, and kg-fact bit 14
    /// (`factVectorsIndexed`) on every ACTIVE fact that carries it, all in
    /// one serializable transaction, so the span-encode duty re-encodes the
    /// estate's drawers and facts under the new model. Idempotent:
    /// activating the already-active model still clears the bits (a forced
    /// re-encode), which is the safe direction.
    ///
    /// A RETIRED fact keeps bit 14: on a retired fact the bit means "span
    /// vectors may still exist and must be deleted", and the duty's
    /// retired-fact sweep deletes them under every registered model lane, the
    /// one being replaced included. Clearing it here would orphan those rows.
    ///
    /// An ACTIVE fact's rows under the replaced model stay in place when its
    /// bit is cleared; activation does not reclaim rows by model (SynapseKit's
    /// `reclaimRetiredVectorRows` runs only from `mootx01 upgrade`, over the
    /// retired dense-family ids). Those rows cannot be orphaned by a later
    /// retirement: every kg-fact retire in `DrawerStore` (`withdrawKGFact`
    /// and the extraction publication's replacement retire) sets bit 14 on
    /// the retired row, so the sweep deletes the fact's rows under every lane
    /// whatever the bit read before the retire.
    ///
    /// - Returns: the number of drawers whose bit 27 was cleared (the fact
    ///   clear is not counted).
    /// - Throws: `LocusKitError.invalidContent` when no row has `modelID`.
    @discardableResult
    public func activate(modelID: String) async throws -> Int {
        return try await storage.transaction(isolation: .serializable) { txn in
            try await RegistryActiveBit.activate(table: "encoder_models", key: "model_id", id: modelID,
                                                 flag: EncoderModelRow.activeFlag, in: txn.rowStore)
            // Estate-wide bit 27 clear: projected read of the rows that
            // carry the bit, then one UPDATE per row with the literal
            // cleared value (RowStore has no bitwise UPDATE expression).
            let carriers = try await txn.rowStore.query(
                table: "drawers",
                where: .bitmaskAll(Column(table: "drawers", name: "operationalBitmap"),
                                   mask: DrawerFeatureFlags.spanIndexed.rawValue),
                orderBy: [], limit: nil, offset: nil,
                columns: ["id", "operationalBitmap"]
            )
            var cleared = 0
            for row in carriers {
                guard case let .text(id) = row["id"] ?? .null else { continue }
                let current = storedBitmapValue(row["operationalBitmap"])
                cleared += try await txn.rowStore.update(
                    table: "drawers",
                    values: ["operationalBitmap": .bitmap(current & ~DrawerFeatureFlags.spanIndexed.rawValue)],
                    where: .eq(Column(table: "drawers", name: "id"), .text(id)) // id-binding: stored-row key; row read by activation
                )
            }
            // Estate-wide fact bit 14 clear, currently believed facts only (the
            // declared cluster-A raws), the same projected-read-then-literal-update
            // shape as the drawer clear.
            let factCarriers = try await txn.rowStore.query(
                table: "kg_facts",
                where: .and([
                    DeclaredStateRaws.membership(Column(table: "kg_facts", name: "g_state_cluster"),
                                                 DeclaredStateRaws.currentlyBelieved),
                    .bitmaskAll(Column(table: "kg_facts", name: "operationalBitmap"),
                                mask: KGFact.factVectorsIndexedFlag),
                ]),
                orderBy: [], limit: nil, offset: nil,
                columns: ["id", "operationalBitmap"]
            )
            for row in factCarriers {
                guard case let .text(id) = row["id"] ?? .null else { continue }
                let current = storedBitmapValue(row["operationalBitmap"])
                _ = try await txn.rowStore.update(
                    table: "kg_facts",
                    values: ["operationalBitmap": .bitmap(current & ~KGFact.factVectorsIndexedFlag)],
                    where: .eq(Column(table: "kg_facts", name: "id"), .text(id))
                )
            }
            return cleared
        }
    }
}
