// DrawerStore+RecallRatings.swift
//
// `recallRatings`: tournament ratings by drawer id.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    public func recallRatings(ids: [String]) async throws -> [String: RecallRating] {
        var result: [String: RecallRating] = [:]
        if ids.isEmpty { return result }
        guard try await storage.currentSchemaVersion(for: RecallRating.schema.kitID) > 0 else {
            return result
        }
        for id in ids where result[id] == nil {
            let row = try await LocusID.preferredRow(table: "recall_ratings", column: "drawer_id", id: id,
                rows: storage.rowStore)
            guard let row else { continue }
            result[id] = RecallRating(
                drawerID: Self.string(row["drawer_id"]),
                rating: Self.optDouble(row["rating"]) ?? 0,
                contests: Int(Self.int64(row["contests"])),
                updatedAt: try Self.date(table: "recall_ratings", column: "updated_at", row["updated_at"])
            )
        }
        return result
    }
}
