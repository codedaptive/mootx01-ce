// DrawerStore+readDiary.swift
//
// `readDiary`: Most-recent N non-tombstoned entries for an agent, newest first.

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
    /// Most-recent N non-tombstoned entries for an agent, newest first.
    public func readDiary(agentName: String, lastN: Int = 10) async throws -> [DiaryEntry] {
        let rows = try await storage.rowStore.query(
            table: "diary",
            where: .and([
                .eq(Column(table: "diary", name: "agentName"), .text(agentName)),
                .isNull(Column(table: "diary", name: "tombstonedAt"))
            ]),
            orderBy: [OrderClause(column: Column(table: "diary", name: "filedAt"), direction: .descending)],
            limit: lastN, offset: nil
        )
        return try rows.map(Self.diaryFromRow)
    }

    /// Most-recent N non-tombstoned entries for an agent in a wing.
    public func readDiary(agentName: String, in wing: String, lastN: Int = 10) async throws -> [DiaryEntry] {
        let rows = try await storage.rowStore.query(
            table: "diary",
            where: .and([
                .eq(Column(table: "diary", name: "agentName"), .text(agentName)),
                .eq(Column(table: "diary", name: "wing"), .text(wing)),
                .isNull(Column(table: "diary", name: "tombstonedAt"))
            ]),
            orderBy: [OrderClause(column: Column(table: "diary", name: "filedAt"), direction: .descending)],
            limit: lastN, offset: nil
        )
        return try rows.map(Self.diaryFromRow)
    }
}
