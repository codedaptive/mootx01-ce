// SQLiteLimitLengthTests.swift
//
// Defense-in-depth: verify that SQLiteConnection
// applies the SQLITE_LIMIT_LENGTH guard on connection open.
//
// ## What the limit call actually does
//
// SQLite's `sqlite3_limit(SQLITE_LIMIT_LENGTH, newVal)` is clamped to the
// compile-time SQLITE_MAX_LENGTH, which is 2,147,483,645 bytes in the vendored
// SQLCipher build (the same define the Rust port uses). Passing 0x7fffffff
// therefore lands on that ceiling, not on INT_MAX (2,147,483,647). The call
// restores the limit to the compile-time ceiling in case a prior sqlite3_limit
// call lowered it on the same handle. The primary fix for the >1 GB blob
// rejection (ee#49) is chunked basis persistence (Parts 1+2); this call is
// defense-in-depth only.
//
// ## Test approach
//
// The test imports SQLCipher (which exposes the raw sqlite3_* C API, available
// because PersistenceKitSQLiteTests already depends on it). It opens a raw
// SQLite handle, applies the same limit call SQLiteConnection.init applies,
// then queries the current limit with sqlite3_limit(handle, type, -1) (passing
// -1 queries without changing the limit). The returned value must be at the
// compile-time maximum (2,147,483,645 in the vendored build). The assertion
// below requires exactly that value, the same one the Rust port's limit test pins.

import Testing
import Foundation
import SQLCipher
import PersistenceKitSQLite
import PersistenceKitTestSupport

@Suite("SQLiteLimitLength", .persistenceScratchDirectory)
struct SQLiteLimitLengthTests {

    /// Verify that after calling `sqlite3_limit(handle, SQLITE_LIMIT_LENGTH, 0x7fffffff)`
    /// — exactly what `SQLiteConnection.init` does — the effective limit is at the
    /// compile-time maximum (2,147,483,645 in the vendored SQLCipher build).
    ///
    /// SQLite clamps the new-value argument to `SQLITE_MAX_LENGTH`, so the effective
    /// value is exactly 2,147,483,645, not INT_MAX (2,147,483,647), in this
    /// configuration. The call is
    /// still correct as a defensive restore in case an earlier `sqlite3_limit` call
    /// lowered the per-connection limit.
    ///
    /// Passing -1 as the new-value argument queries without changing the limit, which
    /// lets us confirm the prior `set` call took effect without double-setting it.
    @Test("SQLITE_LIMIT_LENGTH is at compile-time maximum after connection-open guard")
    func limitLengthAtCompileTimeMaximum() throws {
        // Open a raw SQLite connection in a scratch file.
        let url = PersistenceScratchDirectory.url("pk-limit-test.sqlite3")
        var handle: OpaquePointer?
        let openRC = try SQLiteOpen.sqliteOpenV2(url.path, &handle, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
        guard openRC == SQLITE_OK, let handle else {
            if let h = handle { sqlite3_close_v2(h) }
            Issue.record("SQLiteOpen.sqliteOpenV2 failed with code \(openRC)")
            return
        }
        defer {
            sqlite3_close_v2(handle)
        }

        // Apply the same limit SQLiteConnection.init applies.
        // The return value is the previous limit (the build-time default);
        // discarded — we care only about the resulting effective value.
        _ = sqlite3_limit(handle, SQLITE_LIMIT_LENGTH, 0x7fffffff)

        // Query the current limit by passing -1 (read-only, does not change the limit).
        let effective = sqlite3_limit(handle, SQLITE_LIMIT_LENGTH, -1)

        // The ceiling must be ABOVE SQLite's 1e9 stock default, which proves the
        // SQLITE_MAX_LENGTH define on the SQLCipher target took effect.
        //
        // A `>= 1_000_000_000` assertion is NOT sufficient: sqlite3_limit clamps to the
        // compile-time
        // SQLITE_MAX_LENGTH, so with the stock define the guard call is a silent
        // no-op and lands on exactly 1e9 — passing a `>=` check while the 1 GB
        // ceiling it was meant to lift is still fully in force. A real estate
        // then failed a >1 GB bind after chunked basis persistence shipped.
        #expect(
            effective == 2_147_483_645,
            "SQLITE_LIMIT_LENGTH must equal the vendored SQLITE_MAX_LENGTH define (2,147,483,645) — the define on the SQLCipher target is missing or ineffective; got \(effective)"
        )
    }
}
