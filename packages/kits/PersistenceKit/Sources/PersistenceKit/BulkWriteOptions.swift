// BulkWriteOptions.swift
//
// The options of one bulk-write bracket (`Storage.withBulkWrites(options:_:)`).
// Contract: every option is off by default, so `BulkWriteOptions()` (`.durable`)
// is the plain `withBulkWrites(_:)` bracket. Only the outermost open bracket's
// options count; a backend that does not act on an option ignores it.

/// How one bulk-write bracket may trade safety for speed. Off by default.
public struct BulkWriteOptions: Sendable, Hashable {
    /// Let the outermost bracket turn the SQLite write connection's
    /// `PRAGMA synchronous` OFF for its span and restore the saved level when
    /// it closes, on success and on failure. A restore that fails stays
    /// pending and the close skips its checkpoint; every later write retries
    /// the restore first and is refused with `backendError` while it fails,
    /// and while it is pending SQLite's checkpoint on close is off, so no
    /// write outside the span runs at OFF, closing the connection included. Committed
    /// transactions are not flushed to stable storage inside the span: an OS
    /// crash or power loss during it can lose transactions committed in it
    /// (and the file may not survive intact); an application crash alone
    /// loses nothing committed.
    /// Ignored on a nested bracket and by backends other than SQLite.
    public var relaxesDurability: Bool

    public init(relaxesDurability: Bool = false) {
        self.relaxesDurability = relaxesDurability
    }

    /// Every option off: the bracket `withBulkWrites(_:)` runs.
    public static let durable = BulkWriteOptions()

    /// `relaxesDurability` on.
    public static let relaxedDurability = BulkWriteOptions(relaxesDurability: true)
}
