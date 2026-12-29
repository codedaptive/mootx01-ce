// DrawerStore+getDiaryEntry.swift
//
// `getDiaryEntry`.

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
    public func getDiaryEntry(id: String) async throws -> DiaryEntry? {
        let rows = try await storage.rowStore.query(
            table: "diary",
            where: .eq(Column(table: "diary", name: "id"), .text(id))
        )
        return try rows.first.map(Self.diaryFromRow)
    }
}
