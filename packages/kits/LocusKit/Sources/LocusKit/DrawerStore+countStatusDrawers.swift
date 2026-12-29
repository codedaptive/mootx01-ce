// DrawerStore+countStatusDrawers.swift
//
// `countStatusDrawers`: The drawer counts an estate status reports (`DrawerStatusCounts`), three
// COUNT queries; no drawer row is read.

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
    /// Sensitivity raw values (bits 6–11 of `adjectiveBitmap`) that are
    /// bulk-exportable: normal (0) and elevated (16), the tiers
    /// `AdjectiveSensitivity.isBulkExportable` admits. Every other raw is not,
    /// undefined ones included: `Drawer.adjectiveSensitivity` reads an
    /// undeclared raw as secret.
    private static func bulkExportable(_ table: String) -> StoragePredicate {
        let column = Column(table: table, name: "adjectiveBitmap")
        let mask: Int64 = 0x3F << 6
        return .or([
            .bitwiseEq(column, expected: Int64(AdjectiveSensitivity.normal.rawValue) << 6, mask: mask),
            .bitwiseEq(column, expected: Int64(AdjectiveSensitivity.elevated.rawValue) << 6, mask: mask),
        ])
    }

    /// The drawer counts an estate status reports (`DrawerStatusCounts`),
    /// three COUNT queries; no drawer row is read. A row the full scan
    /// would skip as corrupt (an unparseable timestamp) is counted.
    public func countStatusDrawers() async throws -> DrawerStatusCounts {
        let visible: [StoragePredicate] = [
            .isNull(Column(table: "drawers", name: "tombstonedAt")),
            Self.bulkExportable("drawers"),
        ]
        let state = Column(table: "drawers", name: "adjectiveBitmap")
        let clusterA: StoragePredicate = .or(
            [RowState.active, .pending, .contested, .accepted].map {
                .bitwiseEq(state, expected: Int64($0.rawValue), mask: 0x3F)
            })
        let eligible = visible + [.neq(Column(table: "drawers", name: "content"), .text(""))]
        return DrawerStatusCounts(
            active: try await storage.rowStore.count(table: "drawers", where: .and(visible + [clusterA])),
            subjectEligible: try await storage.rowStore.count(table: "drawers", where: .and(eligible)),
            subjectBearing: try await storage.rowStore.count(
                table: "drawers", where: .and(eligible + [.isNotNull(Column(table: "drawers", name: "subject"))])))
    }
}
