// DrawerStore+TunnelReadHelpers.swift
//
// The tunnel reads' shared parts: the order tunnels are read in, the every-kind term and the chunk size.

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
    /// Stable total order after merging endpoint probes or spelling chunks.
    static func tunnelReadOrder(_ lhs: Tunnel, _ rhs: Tunnel) -> Bool {
        if lhs.filedAt != rhs.filedAt { return lhs.filedAt < rhs.filedAt }
        return lhs.id.utf8.lexicographicallyPrecedes(rhs.id.utf8)
    }

    /// `kind_id` equal to any TunnelKind: names every kind so SQLite seeks
    /// the compound `(kind_id, sourceDrawerId)` / `(kind_id, targetDrawerId)`
    /// indexes for a read anchored on a drawer alone. The tunnels table has
    /// no single-column index on either drawer column, so without this leading
    /// term a drawer-anchored read is a full table scan: 101,443 rows per anchor
    /// on the MemBench estate, the whole of the unionBest graph lane's cost
    /// (call-stack sample and EXPLAIN QUERY PLAN). Every kind is named, so no
    /// row is excluded.
    static let everyTunnelKind: StoragePredicate = .or(TunnelKind.allCases.map {
        .eq(Column(table: "tunnels", name: "kind_id"), .int(Int64($0.rawValue)))
    })

    /// Expanded drawer-id spellings per query in the batched tunnel reads.
    /// An OR chain of 128 terms stays far under SQLite's expression depth
    /// limit (1000), including the kind and liveness terms.
    static let batchedSourceChunk = 128
}
