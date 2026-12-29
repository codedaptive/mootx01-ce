// DrawerStore+setSSCFacts.swift
//
// `setSSCFacts`: writing or clearing one drawer's `ssc_facts` column.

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
    /// Write (or clear, with `nil`) one drawer's SSC facts (Encoder Rerank
    /// Program §6): the grammar-v1 inner text without the `(*[` `]*)`
    /// delimiters, pairs comma-separated. A direct column write like the
    /// subject line: no audit event, no supersession cascade, no lifecycle
    /// or lineage field touched, and no content digest bump (the facts are
    /// derived from `content`, which has its own trail). The enrichment
    /// stage calls this after the drawer write; every content write NULLs
    /// the column again. `now` is the caller's instant for the source
    /// transaction's derived rows.
    ///
    /// - Returns: Count of rows updated (0 = drawer not found; 1 = success).
    @discardableResult
    public func setSSCFacts(_ facts: String?, for drawerId: String, now: Date) async throws -> Int {
        try Self.validateNonEmpty(drawerId, label: "drawerId")
        if let facts, facts.isEmpty {
            throw LocusKitError.invalidContent("ssc_facts must be nil or non-empty")
        }
        return try await sourceTransaction(isolation: .serializable, now: now) { txn in
            guard let row = try await LocusID.preferredRow(table: "drawers", id: drawerId,
                rows: txn.rowStore, columns: ["id"]) else { return 0 }
            return try await txn.rowStore.update(
                table: "drawers", values: ["ssc_facts": facts.map { TypedValue.text($0) } ?? .null],
                where: .eq(Column(table: "drawers", name: "id"), .text(Self.string(row["id"])))) // id-binding: stored-row key
        }
    }
}
