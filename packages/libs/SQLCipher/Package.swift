// swift-tools-version:6.2
//
// Package.swift — SQLCipher
//
// The vendored SQLCipher amalgamation (Community Edition, CommonCrypto) as a
// library of its own (ruling R-43). It sits below PersistenceKit and
// EstateEncryption, which both depend on it; EstateEncryption needs the engine
// and nothing else, and PersistenceKit sits above EstateEncryption.
// Production code that opens estate files links this one product. Every SQLite
// connection, in production code and test fixtures alike, is opened by this
// engine, directly or through PersistenceKitSQLite's `SQLiteOpen`. Some code
// (VaultKit's MemPalace importer, which reads an external ChromaDB file, and
// test fixtures that use the raw C API) also imports the system `SQLite3`
// module for its C declarations, but opens no database through it.

import PackageDescription

let package = Package(
    name: "SQLCipher",
    platforms: [
        .macOS("27.0"),
        .iOS("27.0"),
    ],
    products: [
        .library(name: "SQLCipher", targets: ["SQLCipher"]),
    ],
    targets: [
        // Vendored SQLCipher amalgamation (Community Edition, CommonCrypto). The
        // SQLite backend links this instead of the system SQLite3 module so
        // estates can be whole-file encrypted (SQLITE_HAS_CODEC + sqlite3_key).
        // SQLCIPHER_CRYPTO_CC selects Apple CommonCrypto (→ CoreCrypto), so there
        // is no OpenSSL on Apple. Plain BSD-licensed source (see LICENSE.md);
        // attribution is reproduced in the app's about/licensing surface.
        .target(
            name: "SQLCipher",
            path: "Sources/SQLCipher",
            exclude: ["LICENSE.md"],
            // Privacy manifest (M-MXA-5): declares the amalgamation's
            // required-reason API usage (stat family → FileTimestamp C617.1,
            // statfs/fstatvfs → DiskSpace E174.1) so Xcode's aggregated
            // privacy report picks it up from the resource bundle.
            resources: [.copy("PrivacyInfo.xcprivacy")],
            publicHeadersPath: "include",
            cSettings: [
                .define("SQLITE_HAS_CODEC"),
                .define("SQLCIPHER_CRYPTO_CC"),
                .define("SQLITE_TEMP_STORE", to: "2"),
                // Raise the hard blob/text ceiling from SQLite's 1e9 default to
                // the engine maximum (2^31-3). This is COMPILE-TIME and load
                // bearing: sqlite3_limit() can only LOWER a limit below the
                // compile-time max, never raise it — so the defensive
                // sqlite3_limit(SQLITE_LIMIT_LENGTH, INT_MAX) call in
                // SQLiteConnection is a silent no-op without this define, and
                // any blob or text over 1e9 bytes fails to bind. Every
                // unbounded blob shares the ceiling: chunked basis rows, matrix
                // snapshots and migration progress records alike.
                .define("SQLITE_MAX_LENGTH", to: "2147483645"),
                .define("SQLITE_EXTRA_INIT", to: "sqlcipher_extra_init"),
                .define("SQLITE_EXTRA_INIT_MUTEXED", to: "sqlcipher_extra_init"),
                .define("SQLITE_EXTRA_SHUTDOWN", to: "sqlcipher_extra_shutdown"),
                // Production SQLite build: asserts off. A SwiftPM debug build does
                // not define NDEBUG, which would leave C asserts active while
                // SQLITE_DEBUG is off — a mismatch that references debug-only
                // internals (sqlite3BtreeHoldsAllMutexes, EdupBuf.zEnd, …). Every
                // shipped SQLite builds with NDEBUG; the codec correctness does
                // not depend on SQLite's internal asserts.
                .define("NDEBUG"),
                // Vendored amalgamation, not first-party code: the SQLite/SQLCipher
                // sources trip Apple clang's -Wshorten-64-to-32 (implicit 64→32
                // truncations) and -Wambiguous-macro (MIN/MAX clashing with framework
                // macros) under the macOS 27 SDK — ~125 diagnostics, all inside
                // sqlite3.c. Scoped silence on THIS target only: hand-editing the
                // amalgamation is worse than suppressing warnings we do not own, and
                // there is no behavior change. Owned here (not in each consumer) so
                // path-dep consumers such as Forge inherit a clean build instead of
                // carrying their own local strip. SwiftPM warning control (tools 6.2)
                // rather than unsafe flags, so the setting survives library publish.
                // Product and Swift code are unaffected — they still surface all
                // warnings.
                .disableWarning("shorten-64-to-32"),
                .disableWarning("ambiguous-macro"),
            ],
            linkerSettings: [
                .linkedFramework("Security"),
            ]
        ),
        .testTarget(
            name: "SQLCipherTests",
            dependencies: ["SQLCipher"],
            path: "Tests/SQLCipherTests"
        ),
    ]
)
