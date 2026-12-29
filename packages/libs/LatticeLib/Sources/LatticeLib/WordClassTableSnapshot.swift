// WordClassTableSnapshot.swift

import Foundation

/// One immutable snapshot of the word-class table and its derived
/// membership sets. A snapshot is never mutated in place; a live swap
/// publishes a NEW snapshot, so a reader that has copied the snapshot
/// reference out cannot observe a torn read.
///
/// The noun and verb membership sets are `Set<String>` of lowercased
/// tokens, giving constant-time fast-path lookup (cookbook §2.1).
final class WordClassTableSnapshot: Sendable {
    /// The parsed table, or nil on a corrupted install.
    let table: WordClassTable?
    /// Lowercased noun surface forms for constant-time membership.
    let nounSet: Set<String>
    /// Lowercased verb surface forms for constant-time membership.
    let verbSet: Set<String>

    init(table: WordClassTable?) {
        self.table = table
        self.nounSet = Set(table?.nouns ?? [])
        self.verbSet = Set(table?.verbs ?? [])
    }
}
