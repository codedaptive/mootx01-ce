// DrawerStore+getLearnedReference.swift
//
// `getLearnedReference`: Fetch a learned reference by id.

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
    /// Fetch a learned reference by id. Returns nil for an absent id — a
    /// routine query miss, not an error, mirroring `getAssociation`.
    public func getLearnedReference(id: String) async throws -> LearnedReference? {
        let rows = try await storage.rowStore.query(
            table: "learned_references",
            where: .eq(Column(table: "learned_references", name: "id"), .text(id))
        )
        return try rows.first.map(Self.learnedReferenceFromRow)
    }
}
