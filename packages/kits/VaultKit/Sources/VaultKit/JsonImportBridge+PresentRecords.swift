import Foundation
import LocusKit
import GeniusLocusKit

extension JsonImportBridge {
    /// Resume check: every seed record whose lineage the estate carries must
    /// be that record exactly (`firstMismatch`), or the import refuses before
    /// any write, naming the FIRST diverging record in file order. A record
    /// whose lineage is present and identical is returned as present (the
    /// import skips it); a record whose lineage is absent is simply not in
    /// the result and is written. Silent overwrite is banned: the import
    /// never changes or shadows a row it did not just write, so a seed that
    /// says something different from the estate builds nothing.
    ///
    /// Reads only the rows of the lineages `occupied` reports, one
    /// `ImportPolicy.bulkWindow`-sized slice of records at a time, so a fresh
    /// import (nothing occupied) reads nothing and a resume reads O(records
    /// already present), never the estate.
    func presentRecords(
        file: JsonSeedFile, handle: EstateHandle, occupied: Set<UUID>, defaultWing: String?
    ) async throws -> [String: PresentRecord] {
        guard !occupied.isEmpty else { return [:] }
        var present: [String: PresentRecord] = [:]
        let candidates = file.records.enumerated().filter {
            occupied.contains(DrawerMapping.lineageID(forStableSourceKey: $0.element.id))
        }
        var start = 0
        while start < candidates.count {
            let slice = candidates[start..<min(start + ImportPolicy.bulkWindow, candidates.count)]
            start += slice.count
            let rows = try await kit.drawers(
                in: handle,
                carryingLineages: slice.map { DrawerMapping.lineageID(forStableSourceKey: $0.element.id) })
            var rowsByLineage: [UUID: [Drawer]] = [:]
            for row in rows { rowsByLineage[row.lineageID, default: []].append(row) }
            let names = try await kit.resolveNodeNames(handle, parentNodeIds: rows.map(\.parentNodeId))
            for (index, record) in slice {
                let lineage = DrawerMapping.lineageID(forStableSourceKey: record.id)
                var firstReason: String?
                var match: Drawer?
                for row in rowsByLineage[lineage] ?? [] {
                    if let reason = Self.firstMismatch(
                        record: record, stored: row, names: names[row.parentNodeId],
                        defaultWing: defaultWing) {
                        firstReason = firstReason ?? reason
                    } else {
                        match = row
                        break
                    }
                }
                guard let match else {
                    throw VaultKitError.adapterError(
                        "record[\(index)] (id \"\(record.id)\"): lineage collision — this id's lineage already exists in the estate with different \(firstReason ?? "content") (resume skips only records stored exactly as the seed says; the JSON lane never overwrites)"
                    )
                }
                present[record.id] = PresentRecord(
                    drawerID: match.id, parentNodeID: match.parentNodeId,
                    subjectMissing: record.subject != nil && match.subject == nil)
            }
        }
        return present
    }
}
