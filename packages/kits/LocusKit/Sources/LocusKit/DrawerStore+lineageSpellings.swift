// DrawerStore+lineageSpellings.swift
//
// `lineageSpellings`: both text spellings of each lineage id, for lineage lookups.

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
    /// Both text spellings of every distinct lineage in one flat list, so the
    /// `IN (...)` chunking bound is on bound values, which is what SQLite
    /// limits. `UUID.uuidString` (upper case) is how this port writes the
    /// column and lower case is how the Rust port writes it; the column is
    /// compared as text, so an estate built by either port needs both asked.
    static func lineageSpellings(_ lineageIDs: [UUID]) -> [TypedValue] {
        var spellings: [TypedValue] = []
        for uuid in Set(lineageIDs) {
            let upper = uuid.uuidString
            spellings.append(.text(upper))
            spellings.append(.text(upper.lowercased()))
        }
        return spellings
    }
}
