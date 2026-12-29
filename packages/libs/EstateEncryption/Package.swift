// swift-tools-version:6.2
import PackageDescription
import Foundation

// EstateEncryption — the plaintext-to-encrypted estate conversion, standalone.
//
// One implementation, several importers. Current importers include the installer behind
// `mootx01 upgrade` (apps/mootx01, MootInstallerCore), MootCommunityDaemon, GeniusLocusKit,
// PersistenceKit and tools/estate-surgery. The list is not exhaustive: confirm importers
// with a graph or text search before sizing a change to this library.
let package = Package(
    name: "EstateEncryption",
    // Matches the SQLCipher product's floor.
    platforms: [.macOS("27.0"), .iOS("27.0")],
    products: [
        .library(name: "EstateEncryption", targets: ["EstateEncryption"]),
    ],
    // R-211: xcodebuild uses scripts/moot-test-xcode.py trait_defines to compile
    // this condition per target. The library's fenced block, the test-support
    // target's fenced files and the fenced test files of both test targets need
    // it; no shipping target or dependent enables this trait.
    traits: [
        .trait(name: "HarnessKeyfile", description: "Defines MOOTX01_HARNESS_KEYFILE for Swift harness key-file custody (R-211, SPEC K-8/H-1); off by default, twin of Rust harness-keyfile, and enabled by no shipping target."),
    ],
    dependencies: [
        // The vendored SQLCipher engine, its only dependency (ruling R-43).
        .package(name: "SQLCipher", path: "../SQLCipher"),
    ],
    targets: [
        // Swift cannot call sqlite3_db_config's variadic API. Keep the fixed-arity
        // entry point private to this package and link the same SQLCipher engine.
        .target(
            name: "EstateEncryptionSQLiteConfig",
            dependencies: [.product(name: "SQLCipher", package: "SQLCipher")],
            path: "Sources/EstateEncryptionSQLiteConfig",
            publicHeadersPath: "include"),
        .target(
            name: "EstateEncryption",
            dependencies: [
                "EstateEncryptionSQLiteConfig",
                .product(name: "SQLCipher", package: "SQLCipher"),
            ],
            path: "Sources/EstateEncryption",
            swiftSettings: [.define("MOOTX01_HARNESS_KEYFILE", .when(traits: ["HarnessKeyfile"]))]),
        // The cross-port conformance twin of rust/examples/convert.rs: the same clone and count,
        // run on the same input, so the two ports can be compared. Not a product, and not exported
        // as one. Built by `make build-one DIR=packages/libs/EstateEncryption`. The unit test
        // target depends on it, so a unit test run builds it too.
        .executableTarget(name: "EstateEncryptionConvert", dependencies: ["EstateEncryption"], path: "Examples/EstateEncryptionConvert"),
        // Test-support target, shared by the unit and integration test targets: one copy of each
        // helper both use (scratch directories, lstat probes, the plaintext estate builder, the
        // daemon recorder, the key-custody scratch). Not a product and not linked into the library
        // target. The files that reach fenced key-custody API (CustodyScratch, makeBackupFolder)
        // sit behind MOOTX01_HARNESS_KEYFILE and use `@testable import EstateEncryption`, so a
        // build without the trait never compiles them.
        .target(
            name: "EstateEncryptionTestSupport",
            dependencies: [
                "EstateEncryption",
                // makePlaintextEstate builds its estate on the SQLCipher C API.
                .product(name: "SQLCipher", package: "SQLCipher"),
            ],
            path: "Tests/EstateEncryptionTestSupport",
            swiftSettings: [.define("MOOTX01_HARNESS_KEYFILE", .when(traits: ["HarnessKeyfile"]))]),
        // The default lane builds without the trait and runs the always-compiled
        // tests. The key custody suites in this target and in the integration
        // target are fenced behind MOOTX01_HARNESS_KEYFILE; run them with the
        // trait using the commands in ESTATEENCRYPTION_SPEC section 10.
        .testTarget(
            name: "EstateEncryptionTests",
            dependencies: [
                "EstateEncryption",
                "EstateEncryptionConvert",
                "EstateEncryptionSQLiteConfig",
                "EstateEncryptionTestSupport",
                // The verification tests build and close their own SQLite
                // databases; the library exposes no close call.
                .product(name: "SQLCipher", package: "SQLCipher"),
            ],
            path: "Tests/EstateEncryptionTests",
            swiftSettings: [.define("MOOTX01_HARNESS_KEYFILE", .when(traits: ["HarnessKeyfile"]))]),
    ]
)

// Tests/Integration/ selects the integration group (scripts/moot-test). The encrypting-path
// guard tests and the ten install-key tests that stage, link and rename real files build
// real scratch files or a real SQLite estate, so they do not belong in unit (rule 11).
// moot-test exports GROUP for group runs and unsets it for unit, so a unit run never declares
// or compiles this target.
if ProcessInfo.processInfo.environment["GROUP"] == "integration" {
    package.targets.append(.testTarget(
        name: "EstateEncryptionIntegrationTests",
        dependencies: [
            "EstateEncryption",
            // The guard tests build a real SQLite estate with the support target's
            // makePlaintextEstate, which links SQLCipher.
            "EstateEncryptionTestSupport",
        ],
        path: "Tests/Integration/EstateEncryptionIntegrationTests",
        swiftSettings: [.define("MOOTX01_HARNESS_KEYFILE", .when(traits: ["HarnessKeyfile"]))]))
}
