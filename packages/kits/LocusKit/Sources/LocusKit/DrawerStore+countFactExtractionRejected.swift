// DrawerStore+countFactExtractionRejected.swift
//
// `countFactExtractionRejected`: Live drawers the active recipe rejected (bit 29 set): the
// rejected corpus.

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
    /// Live drawers the active recipe rejected (bit 29 set): the rejected corpus.
    public func countFactExtractionRejected() async throws -> Int {
        try await storage.rowStore.count(table: "drawers", where: .and([
            Self.factExtractionSourcePredicate,
            .bitmaskAll(Column(table: "drawers", name: "operationalBitmap"),
                        mask: DrawerFeatureFlags.factsRejected.rawValue),
        ]))
    }
}
