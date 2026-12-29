// DrawerStore+countRetiredFactVectorHolders.swift
//
// `countRetiredFactVectorHolders`: Count of retired kg-facts still holding span vectors (bit 14
// set), the same set `retiredFactVectorHolders` pages.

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
    /// Count of retired kg-facts still holding span vectors (bit 14 set), the
    /// same set `retiredFactVectorHolders` pages. Part of the span-encode
    /// duty's debt so the duty runs to delete them; not part of the
    /// `facts.vectors` lane, which counts facts owed vectors. The index's WHERE
    /// is written as a literal (`.literal`), so that part reads
    /// `idx_kg_facts_vector_holders_bytes` alone (with bound values SQLite re-checked
    /// each holder's bitmap in its table row). Undeclared raws 4-15 are a second
    /// count, `undeclaredHolderPredicate`.
    public func countRetiredFactVectorHolders() async throws -> Int {
        let indexed = try await storage.rowStore.count(
            table: "kg_facts", where: .literal(Self.retiredFactVectorHolderPredicate))
        let undeclared = try await storage.rowStore.count(
            table: "kg_facts", where: Self.undeclaredHolderPredicate)
        return indexed + undeclared
    }
}
