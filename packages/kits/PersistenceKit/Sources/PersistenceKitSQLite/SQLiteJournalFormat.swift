// SQLiteJournalFormat.swift
//
// The journal format of a plaintext estate file (PERSISTENCEKIT_SPEC B-35).

/// The journal format a plaintext SQLite header records in bytes 18-19 (the
/// write and read file-format versions).
public enum SQLiteJournalFormat: Sendable, Equatable, Hashable {
    /// Bytes 18-19 read 1: a rollback-journal file.
    case rollback
    /// Bytes 18-19 read 2: a WAL file.
    case wal
}
