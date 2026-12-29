#if DEBUG
@testable internal import EstateEncryption

/// Test-only forwarding of EstateEncryption's real SQLite initialisation seam.
///
/// The production initialisation result is read first; this seam replaces only the
/// refusal decision. No fake error is fabricated: PersistenceKit's own open maps
/// the refusal to `StorageError.sqliteInitializeFailed(rc:)`.
/// This module is empty outside DEBUG: Release builds compile it and export nothing.
public final class SQLiteInitializeOverride: Sendable {
    private let instance: EstateEncryptionMigrator.SQLiteInitializeOverride

    // Internal access lets both `withSQLiteInitializeOverride` overloads install the
    // same lifetime-long instance without exposing an EstateEncryption type through
    // the public API.
    var inner: EstateEncryptionMigrator.SQLiteInitializeOverride { instance }

    /// Creates a test seam whose initialiser runs at most once under a lock.
    ///
    /// The initialiser must not open through the same seam, because doing so would
    /// re-enter that lock. Repeated and nested scopes retain the same cached result.
    public init(_ initialiser: @escaping @Sendable () -> Int32) {
        instance = EstateEncryptionMigrator.SQLiteInitializeOverride(initialiser)
    }

    /// The real seam's cached result; the first read runs the initialiser once.
    public var result: Int32 { instance.result }

    /// The real seam's run count: zero before its first result read, one afterward.
    public var initialiserRuns: Int { instance.initialiserRuns }
}
#endif
