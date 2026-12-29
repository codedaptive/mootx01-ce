// AdmissionOpenWALFixtures.swift
// AdmissionOpenTests setup: the zero-length main file beside a committed -wal.

import CryptoKit
import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitSQLiteConfig
import PersistenceKitTestSupport
import SQLCipher
import SubstrateTypes
import Testing

/// The first four bytes of a SQLite WAL file's header (big-endian magic 0x377f0682
/// or 0x377f0683; the last bit selects the checksum byte order).
let walMagics: Set<Data> = [Data([0x37, 0x7f, 0x06, 0x82]), Data([0x37, 0x7f, 0x06, 0x83])]

/// A ZERO-LENGTH main file beside a NON-EMPTY, valid, committed `-wal`. This is an
/// artificial corruption/recovery fixture, not a shape claimed to be common: the G4
/// crashed writer (WAL frames left by SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, every handle
/// closed) is built at `url`, then ONLY the main file is truncated to 0 bytes with
/// plain file IO. The `-wal` is never opened again, so its frames stay exactly as
/// the writer committed them. `keyHex` keys the writer (the frames are ciphertext).
/// By the contract this is not the `empty` identity (that needs the `-wal` absent
/// or empty), and S-228 requires an existing `-wal` to stay byte-identical.
/// Returns the `-wal` hash and size, pinned before any call under test.
func zeroLengthMainBesideCommittedWAL(at url: URL, keyHex: String?) throws -> (walHash: String, walSize: Int) {
    try rawFixture(at: url, keyHex: keyHex, keepWALFramesOnClose: true, [
        "CREATE TABLE crashed (id TEXT PRIMARY KEY, n INTEGER)",
        "PRAGMA journal_mode = WAL",
        "PRAGMA wal_autocheckpoint = 0",
        "INSERT INTO crashed VALUES ('a', 1)",
        "INSERT INTO crashed VALUES ('b', 2)",
        "INSERT INTO crashed VALUES ('c', 3)",
    ])
    let handle = try FileHandle(forWritingTo: url)
    try handle.truncate(atOffset: 0)
    try handle.close()
    let walPath = url.path + "-wal"
    try #require(fileSize(url.path) == 0, "precondition: the main file is zero bytes")
    let walSize = try #require(fileSize(walPath), "precondition: the -wal exists")
    // 32 bytes is the WAL header alone; more means at least one frame.
    try #require(walSize > 32, "precondition: the -wal holds committed frames, not only its header (\(walSize) B)")
    let walHead = try Data(contentsOf: URL(fileURLWithPath: walPath)).prefix(4)
    try #require(walMagics.contains(Data(walHead)), "precondition: the -wal carries the WAL magic")
    let walHash = try #require(try sha256(walPath))
    return (walHash, walSize)
}
