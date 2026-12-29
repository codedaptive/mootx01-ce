// swift-tools-version:6.2

import Foundation
import PackageDescription

let package = Package(
    name: "FactExtractionKit",
    platforms: [
        .macOS("27.0"),
        .iOS("27.0"),
    ],
    products: [
        .library(name: "FactExtractionKit", targets: ["FactExtractionKit"]),
        .library(name: "FactExtractionKitProviders", targets: ["FactExtractionKitProviders"]),
    ],
    dependencies: [
        .package(path: "../ModelRuntimeKit"),
        .package(path: "../CorpusKit"),
        // MootProductIdentity: the logging subsystem the providers' OSLog
        // loggers name, spelled once (no identity literal outside it).
        .package(path: "../../libs/MootProductIdentity"),
    ],
    targets: [
        .target(
            name: "FactExtractionKit",
            path: "Sources/FactExtractionKit"
        ),
        .target(
            name: "FactExtractionKitProviders",
            dependencies: ["FactExtractionKit",
                .product(name: "CorpusKitProviders", package: "CorpusKit"),
                .product(name: "ModelRuntimeKit", package: "ModelRuntimeKit"),
                .product(name: "ModelRuntimeKitProviders", package: "ModelRuntimeKit"),
                .product(name: "MootProductIdentity", package: "MootProductIdentity")],
            path: "Sources/FactExtractionKitProviders"
        ),
        .target(
            name: "FactExtractionKitTestSupport",
            dependencies: ["FactExtractionKit",
                "FactExtractionKitProviders",
                .product(name: "CorpusKitProviders", package: "CorpusKit"),
                .product(name: "ModelRuntimeKit", package: "ModelRuntimeKit"),
                .product(name: "ModelRuntimeKitTestSupport", package: "ModelRuntimeKit")],
            path: "Tests/FactExtractionKitTestSupport"
        ),
        .testTarget(
            name: "FactExtractionKitTests",
            dependencies: [
                "FactExtractionKit",
                "FactExtractionKitProviders",
                "FactExtractionKitTestSupport",
                .product(name: "CorpusKit", package: "CorpusKit"),
                .product(name: "ModelRuntimeKitProviders", package: "ModelRuntimeKit"),
                .product(name: "ModelRuntimeKitTestSupport", package: "ModelRuntimeKit"),
            ],
            path: "Tests/FactExtractionKitTests"
        ),
        // The integration group (rule 11, S-456): tests that write and load real files. Fixtures use #filePath from Tests/Conformance.
        .testTarget(
            name: "FactExtractionKitIntegrationTests",
            dependencies: [
                "FactExtractionKit",
                "FactExtractionKitProviders",
                "FactExtractionKitTestSupport",
                .product(name: "ModelRuntimeKit", package: "ModelRuntimeKit"),
                .product(name: "ModelRuntimeKitProviders", package: "ModelRuntimeKit"),
                .product(name: "ModelRuntimeKitTestSupport", package: "ModelRuntimeKit"),
            ],
            path: "Tests/Integration/FactExtractionKitIntegrationTests"
        ),
    ]
)
// Tests/Validation/ selects the validation group (scripts/moot-test, S-456).
// A validation test compares a measurement with a target.
// moot-test exports GROUP for group runs and unsets it for unit, so a unit run never declares or compiles this target.
if ProcessInfo.processInfo.environment["GROUP"] == "validation" {
    package.targets.append(.testTarget(
        name: "FactExtractionKitValidationTests",
        dependencies: ["FactExtractionKit", "FactExtractionKitProviders", "FactExtractionKitTestSupport",
                       .product(name: "ModelRuntimeKit", package: "ModelRuntimeKit"),
                       .product(name: "ModelRuntimeKitProviders", package: "ModelRuntimeKit"),
                       .product(name: "ModelRuntimeKitTestSupport", package: "ModelRuntimeKit")],
        path: "Tests/Validation/FactExtractionKitValidationTests"
    ))
}
