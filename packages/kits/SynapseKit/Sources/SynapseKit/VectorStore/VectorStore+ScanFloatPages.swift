// VectorStore+ScanFloatPages.swift
// Paged float scans over the vectors table.

import PersistenceKit

extension VectorStore {

    /// One pass of the float table scan under a fixed `generation`: page
    /// through the model's float rows in `item_id` order and rank them.
    ///
    /// Only `item_id`, `vector_index` and `payload` are read. (item_id,
    /// vector_index) is unique within one model and generation (the table's
    /// UNIQUE constraint), so those two decide every tie the engine order
    /// leaves, and the model id and version carried by a full record key add
    /// nothing. `dim` is not read: it is NOT NULL and the store writes it from
    /// the payload, so the payload's length is the dimension.
    func _scanFloatPages(
        modelID: String,
        generation: Int64,
        probe: [Float],
        k: Int,
        nearest: Bool,
        metric: FloatMetric,
        acceptingItemID: (@Sendable (String) -> Bool)?
    ) async throws -> [(distance: Float, itemID: String)] {
        var top = FloatScanTopK(k: k, nearest: nearest)
        if k <= 0 { return [] }
        let pageRows = floatScanPageRowsOverride > 0
            ? floatScanPageRowsOverride
            : floatScanPageRows(dim: probe.count, budgetBytes: kFloatScanPageBudgetBytes)
        let itemIDColumn = Column(table: "vectors", name: "item_id")
        let byItem = [OrderClause(column: itemIDColumn)]
        // The model's serving-generation float rows, optionally narrowed.
        func modelRows(_ extra: StoragePredicate?) -> StoragePredicate {
            var all: [StoragePredicate] = [
                .eq(Column(table: "vectors", name: "kind"),
                    .int(Int64(VectorKind.float32.rawValue))),
                .eq(Column(table: "vectors", name: "model_id"), .text(modelID)),
                .eq(Column(table: "vectors", name: "generation"), .int(generation))
            ]
            if let extra { all.append(extra) }
            return .and(all)
        }
        func fetch(
            _ predicate: StoragePredicate, limit: Int?, order: [OrderClause]
        ) async throws -> [StorageRow] {
            try await storage.rowStore.query(
                table: "vectors", where: predicate, orderBy: order,
                limit: limit, offset: nil, columns: kFloatScanColumns)
        }

        // Where the next page starts: `item_id >= item` (an item cut by the
        // previous page) or `item_id > item` (an item already read whole).
        var resume: (item: String, inclusive: Bool)?
        while true {
            let after: StoragePredicate? = resume.map { from in
                from.inclusive
                    ? .gte(itemIDColumn, .text(from.item))
                    : .gt(itemIDColumn, .text(from.item))
            }
            let rows = try await fetch(modelRows(after), limit: pageRows, order: byItem)
            let itemIDs = rows.map { row -> String in
                if case let .text(id)? = row["item_id"] { return id }
                return ""
            }
            let plan = planFloatScanPage(itemIDs: itemIDs, limit: pageRows)
            probe.withUnsafeBufferPointer { lanes in
                for row in rows[..<plan.completeRows] {
                    offerFloatScanRow(&top, row: row, probe: lanes, metric: metric,
                                      acceptingItemID: acceptingItemID)
                }
            }
            switch plan.end {
            case .done:
                return top.matches
            case .resumeAtItem:
                resume = (item: itemIDs[plan.completeRows], inclusive: true)
            case .readItemWhole:
                // One item fills a page: read all of its rows in one unpaged
                // query (the peak grows by this one item only), then continue
                // after it.
                let item = itemIDs[0]
                let whole = try await fetch(
                    modelRows(.eq(itemIDColumn, .text(item))), limit: nil, order: [])
                probe.withUnsafeBufferPointer { lanes in
                    for row in whole {
                        offerFloatScanRow(&top, row: row, probe: lanes, metric: metric,
                                          acceptingItemID: acceptingItemID)
                    }
                }
                resume = (item: item, inclusive: false)
            }
        }
    }
}
