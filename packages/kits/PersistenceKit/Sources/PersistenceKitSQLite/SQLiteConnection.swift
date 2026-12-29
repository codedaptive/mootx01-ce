// SQLiteConnection.swift
//
// Thin Swift wrapper around the C sqlite3 API. Per-estate single
// connection (SQLite WAL mode handles multi-reader concurrency).
// Over 150 lines: Swift requires stored properties, designated initializers and deinit in the class declaration.

import Foundation
import EstateEncryption
import MootProductIdentity
import OSLog
import SubstrateTypes
import SQLCipher
import PersistenceKit
import PersistenceKitSQLiteConfig
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical
// Swift+Rust implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need SimHash, Hamming, OR-reduce, Fingerprint256 ops, HammingNN
// top-K, HLC, AuditGate, MatrixDecay, AuditLogFold, Bradley-Terry,
// NMF, FFT, eigenvalue centrality, or any other substrate primitive,
// it's already in SubstrateTypes / SubstrateKernel / SubstrateML.
// CI catches drift four ways. See packages/libs/Substrate{Types,
// Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────

package final class SQLiteConnection: @unchecked Sendable {
    var handle: OpaquePointer?
    #if DEBUG
    var statementRecorder: SQLStatementRecorder?
    #endif
    let url: URL
    let busyTimeout: TimeInterval
    /// `PRAGMA cache_size` for every setup-pragma run, or nil for none
    /// (`applyCacheAndTempStore()`).
    let cacheSize: Int?
    /// `PRAGMA temp_store` choice for every setup-pragma run
    /// (`applyCacheAndTempStore()`).
    let tempStore: SQLiteTempStore
    let synchronous: SQLiteSynchronous
    var keyLiteral: String?

    /// Open (creating when absent) the SQLite file at `url`. `keyHex` is the
    /// whole-file key as 64 hex characters; `nil` or empty opens without a
    /// key. Any other key is refused with `invalidConfiguration` before the
    /// directory or file is created (`SQLCipherRawKey`). An orphaned estate
    /// (`<url>.pre-encryption` present, with `url` absent or a zero-length
    /// regular file) is refused first, before anything is created, by
    /// `refusePreEncryptionOrphan(at:)` (R-93). A failed process initialisation
    /// throws `StorageError.sqliteInitializeFailed(rc:)` before any handle opens.
    /// Right after the open, before the key, the busy timeout is set through the
    /// C API (`setBusyTimeout`), so the setup pragmas wait up to `busyTimeout`
    /// for a lock another connection holds.
    /// A keyed open is refused with `backendError` if the cipher is inactive or its status query fails,
    /// immediately after keying and before any other statement runs.
    ///
    /// `openedHandle` is a handle `classifyForOrdinaryOpen(at:)` already opened on
    /// `url`, with no SQL run on it. It takes the place of this init's own open;
    /// every other step runs as without it. A refusal before the open closes it
    /// with `sqlite3_close`; once taken, the connection owns it.
    init(
        url: URL, busyTimeout: TimeInterval, keyHex: String? = nil,
        cacheSize: Int? = nil, tempStore: SQLiteTempStore = .sqliteDefault,
        openedHandle: OpaquePointer? = nil, synchronous: SQLiteSynchronous = .normal
    ) throws {
        let literal: String?
        do {
            // First statement: an orphaned estate is refused before the key literal is built
            // or the directory is created (R-93, ESTATEENCRYPTION_SPEC § 4.1). An absent path
            // is not opened first; an existing zero-length file may already be open on
            // `openedHandle`, the classification's handle, with no SQL run on it.
            try Self.refusePreEncryptionOrphan(at: url)
            literal = try SQLCipherRawKey.literal(forKeyHex: keyHex)
            // Ensure parent directory exists.
            let parent = url.deletingLastPathComponent()
            try FileManager.default.createDirectory(at: parent, withIntermediateDirectories: true)

            // Refuse a pre-planted symlink at the DB path before the
            // first open. Shared guard — see `refuseSymlink(at:operation:)`.
            try Self.refuseSymlink(at: url, operation: "open")
        } catch {
            // No SQL has run on the early handle, so this close cannot touch the file.
            if let openedHandle { sqlite3_close(openedHandle) }
            throw error
        }
        self.url = url
        self.busyTimeout = busyTimeout
        self.cacheSize = cacheSize
        self.tempStore = tempStore
        self.synchronous = synchronous
        self.keyLiteral = literal

        let flags = SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE | SQLITE_OPEN_FULLMUTEX
        // A nil return is reserved for `nilWhenVanished`; this open never asks for it.
        guard let opened = try openedHandle ?? Self.openHandle(
            path: url.path, flags: flags, failurePrefix: "sqlite open", fallbackMessage: "open failed")
        else {
            throw StorageError.backendError(underlying: "sqlite open: open failed")
        }
        handle = opened
        try Self.setBusyTimeout(busyTimeout, on: opened)

        // Whole-database at-rest encryption (Mode 3 / FullDatabase): supply the
        // estate key before any other access so SQLCipher can decrypt page 1
        // (the schema) and every content page. This MUST be the first statement
        // on the connection. With no key (modes 1/2) it is skipped and the file
        // is a normal unencrypted SQLite database. A failure here leaves the
        // handle set, and `deinit` closes it.
        if let keyLiteral {
            try Self.applyKey(keyLiteral, to: opened, failurePrefix: "")
        }

        Self.protectEstateFiles(at: url)
        try applySetupPragmas()
    }

    /// Open the EXISTING file at `url` without creating it (no `SQLITE_OPEN_CREATE`),
    /// for the admission open (`SQLiteStorage.admit(configuration:)`). Returns nil when
    /// nothing is at `url` any more: SQLite reports `SQLITE_CANTOPEN` with the system
    /// errno `ENOENT` (the file vanished after the caller's `lstat`).
    ///
    /// In order: the open through `SQLiteOpen` (R-261), double-quoted strings off,
    /// `SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE` set (so closing this connection never
    /// checkpoints or deletes a `-wal`), and the busy timeout through
    /// `sqlite3_busy_timeout` (so every later read waits up to `busyTimeout` for a
    /// lock). All three go through the C API and no SQL runs, so the caller can
    /// first inspect the file through this connection's own descriptor
    /// (`mainFileHead()`) and then key it with `applyExistingFileKey(keyHex:)`,
    /// whose `PRAGMA key` is the connection's first statement. It runs none of the
    /// setup that writes or changes the file: no Data Protection, no chmod, no
    /// journal mode, no other pragma. `runDeferredSetup()` runs those. The caller
    /// has already run the key literal, symlink, R-55 and R-93 guards on `url`.
    init?(
        existingFileAt url: URL, busyTimeout: TimeInterval,
        cacheSize: Int? = nil, tempStore: SQLiteTempStore = .sqliteDefault,
        synchronous: SQLiteSynchronous = .normal
    ) throws {
        let flags = SQLITE_OPEN_READWRITE | SQLITE_OPEN_FULLMUTEX
        guard let opened = try Self.openHandle(
            path: url.path, flags: flags, failurePrefix: "sqlite open", fallbackMessage: "open failed",
            nilWhenVanished: true)
        else { return nil }
        do {
            let ckptRC = persistencekit_sqlite_set_no_ckpt_on_close(opened, 1)
            guard ckptRC == SQLITE_OK else {
                throw StorageError.backendError(
                    underlying: "sqlite open: setting no-checkpoint-on-close failed: \(String(cString: sqlite3_errstr(ckptRC))); rc=\(ckptRC)")
            }
            try Self.setBusyTimeout(busyTimeout, on: opened)
        } catch {
            sqlite3_close(opened)
            throw error
        }
        self.url = url
        self.busyTimeout = busyTimeout
        self.cacheSize = cacheSize
        self.tempStore = tempStore
        self.synchronous = synchronous
        self.keyLiteral = nil
        self.handle = opened
    }

    /// Per-connection statement cache keyed by SQL text (best-practices §5:
    /// prepared statements reused via the kit). The SQL for a given (table,
    /// column-set / predicate-shape) is identical across a bulk loop, so parsing
    /// per call (sqlite3_prepare_v2 → parser) was a measured hot spot on 50k-row
    /// imports. Bounded: at capacity the whole cache is destroyed and rebuilt —
    /// crude but O(1) amortized, and the estate schema's statement variety
    /// (~a few per table) sits far below the cap in practice.
    /// The cache is bounded at `statementCacheCapacity` (128) statements.
    var statementCache: [String: SQLiteStatement] = [:]

    deinit {
        if let handle { sqlite3_close_v2(handle) }
    }
}
