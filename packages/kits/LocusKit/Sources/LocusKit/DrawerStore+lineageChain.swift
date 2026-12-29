// DrawerStore+lineageChain.swift
//
// `lineageChain`: Return the ids of every drawer sharing the same lineage chain as the drawer
// identified by `drawerId`.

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
    /// Return the ids of every drawer sharing the same lineage chain as
    /// the drawer identified by `drawerId`.
    ///
    /// The lineage chain is all rows whose `lineageID` column matches the
    /// target drawer's `lineageID`. No state filter is applied — active,
    /// superseded, and tombstoned rows are all returned. The target
    /// drawer's own id is included in the result.
    ///
    /// Returns an empty array when `drawerId` does not exist (no row to
    /// read `lineageID` from). Throws on storage errors.
    public func lineageChain(for drawerId: String) async throws -> [String] {
        try await Self.lineageChain(for: drawerId, in: storage.rowStore)
    }
}
