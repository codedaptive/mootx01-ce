// BatchPreload.swift
//
// Hands PullCycle.pull()'s pre-batch _ck_sync_meta map to applyInbound once
// per row. The map holds the stamps read before the batch, so it is right only
// for a row's first record; a later record for the same row gets nil and reads
// fresh, seeing the stamp or row the earlier record left. Cost: at most one
// primary-key read of _ck_sync_meta per repeated row, and only for a policy
// whose gate reads it.
//
// A row counts as asked when it reaches applyInbound, whether or not the apply
// throws, so a record that threw is never assumed to have left no write behind.

import Foundation
import SubstrateTypes

struct BatchPreload {
    private let syncHLCs: [String: HLC]?
    private var asked: Set<String> = []

    init(_ syncHLCs: [String: HLC]?) {
        self.syncHLCs = syncHLCs
    }

    /// The pre-batch map the first time (table, rowKey) is asked, nil after.
    /// The key is built from the decoded table and row key, never the record
    /// name, so every record name form for one row shares it.
    mutating func stamps(table: String, rowKey: UUID) -> [String: HLC]? {
        asked.insert("\(table)|\(rowKey.uuidString)").inserted ? syncHLCs : nil
    }
}
