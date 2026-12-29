import Foundation
import PersistenceKit

/// One source transaction's view of its drawer writes. See
/// `DrawerSourceMutationObserver`.
public protocol DrawerSourceMutationSession: Sendable {
    /// One drawer row changed: `before` is the row before the write (nil on
    /// insert), `after` the row after it (nil on delete). Rows whose content,
    /// parent node, tombstone and low 12 adjective bits are all unchanged are
    /// not reported.
    func observe(before: StorageRow?, after: StorageRow?, rows: any RowStore, now: Date) async throws
    /// The transaction body returned; called once, before commit. A throw
    /// rolls the whole source transaction back.
    func finish(rows: any RowStore, now: Date) async throws
}
