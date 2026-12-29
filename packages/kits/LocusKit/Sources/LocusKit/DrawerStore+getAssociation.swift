// DrawerStore+getAssociation.swift
//
// `getAssociation`: Fetch an association by id.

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
    /// Fetch an association by id. Returns nil for an absent id — a routine
    /// query miss, not an error, mirroring `getTunnel` / `getProposal`.
    public func getAssociation(id: String) async throws -> Association? {
        let rows = try await storage.rowStore.query(
            table: "associations",
            where: .eq(Column(table: "associations", name: "id"), .text(id))
        )
        return try rows.first.map(Self.associationFromRow)
    }
}
