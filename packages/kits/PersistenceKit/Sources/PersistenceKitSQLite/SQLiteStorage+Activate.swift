// SQLiteStorage+Activate.swift
//
// Activation of an admitted storage (PERSISTENCEKIT_SPEC B-35).

extension SQLiteStorage {

    /// Completes an admitted open, then the storage behaves exactly like one from
    /// `init(configuration:)`. A no-op on an ordinary or already activated storage.
    ///
    /// In order: a connection that is read-only at the OS level
    /// (`sqlite3_db_readonly`, e.g. a file of mode 0444) is refused with
    /// `backendError`, before anything changes; then `query_only = 0`,
    /// `SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE` cleared, Data Protection, chmod 0600 on the
    /// main file, `-wal` and `-shm`, `journal_mode = WAL`, synchronous,
    /// wal_autocheckpoint, journal_size_limit, busy_timeout, foreign_keys,
    /// mmap_size, the length limit, and the configured cache_size and temp_store,
    /// the order the ordinary open runs them. Refused with `backendError`
    /// inside a transaction block. When a step fails,
    /// `query_only` and no-checkpoint-on-close are set again and the storage stays
    /// admitted; steps that already ran (the WAL switch, for one) are not undone.
    public func activate() async throws {
        try await backend.activate()
    }
}
