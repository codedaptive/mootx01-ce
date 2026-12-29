// DrawerStore+countFactExtractionDebt.swift
//
// `countFactExtractionDebt`.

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
    public func countFactExtractionDebt() async throws -> Int {
        try await storage.rowStore.count(
            table: "drawers", where: Self.factExtractionDebtPredicate)
    }
}
