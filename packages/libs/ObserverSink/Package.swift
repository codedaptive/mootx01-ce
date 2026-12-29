// swift-tools-version:6.2

import PackageDescription
import Foundation

let group = ProcessInfo.processInfo.environment["GROUP"]

var dependencies: [Package.Dependency] = [
    .package(name: "MootProductIdentity", path: "../MootProductIdentity"),
    // IntellectusLib: the StatsSink protocol and StatSample datum.
    // Zero-dep floor library; layering is correct (ObserverSink is downstream).
    .package(path: "../../libs/IntellectusLib"),
    // PersistenceKit: Storage protocol, SchemaDeclaration, RowStore.
    // PersistenceKitSQLite: SQLiteStorage backend.
    // Both are required because the store serialises samples into SQLite.
    .package(path: "../../kits/PersistenceKit"),
]

var targets: [Target] = [
    .target(
        name: "ObserverSink",
        dependencies: [
            .product(name: "MootProductIdentity", package: "MootProductIdentity"),
            "IntellectusLib",
            "PersistenceKit",
            .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
        ],
        path: "Sources/ObserverSink"
    ),
    .target(
        name: "ObserverSinkSchemaMigrations",
        dependencies: [
            "ObserverSink",
            "PersistenceKit",
            .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
            .product(name: "PersistenceKitSchemaMigrations", package: "PersistenceKit"),
        ]
    ),
    .testTarget(
        name: "ObserverSinkTests",
        dependencies: [
            "ObserverSink",
            "ObserverSinkSchemaMigrations",
            "PersistenceKit",
        ],
        path: "Tests/ObserverSinkTests"
    ),
]
// moot-test exports GROUP for group runs and unsets it for unit, so a unit run never declares or compiles this target.
if group == "integration" {
    // SQLCipher: only the integration target links it, so a unit run does not resolve it.
    dependencies.append(.package(name: "SQLCipher", path: "../SQLCipher"))
    targets.append(.testTarget(
        name: "ObserverSinkIntegrationTests",
        dependencies: [
            "ObserverSink",
            "ObserverSinkSchemaMigrations",
            .product(name: "PersistenceKitSchemaMigrations", package: "PersistenceKit"),
            "IntellectusLib",
            "PersistenceKit",
            .product(name: "PersistenceKitSQLite", package: "PersistenceKit"),
            .product(name: "SQLCipher", package: "SQLCipher"),
        ],
        path: "Tests/Integration/ObserverSinkIntegrationTests"
    ))
}

let package = Package(
    name: "ObserverSink",
    platforms: [
        .macOS("27.0"),
        .iOS("27.0"),
    ],
    products: [
        .library(
            name: "ObserverSink",
            targets: ["ObserverSink"]
        ),
        .library(
            name: "ObserverSinkSchemaMigrations",
            targets: ["ObserverSinkSchemaMigrations"]
        ),
    ],
    dependencies: dependencies,
    targets: targets
)
