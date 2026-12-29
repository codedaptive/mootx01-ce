// swift-tools-version:6.2

import PackageDescription

let package = Package(
    name: "MootIntentKit",
    // macOS 27.0 is the floor of every product this target links: LocusKit,
    // QueueKit, AriaMcpKit, SubstrateTypes and MootProductIdentity all declare it. A lower floor
    // fails at planning with "requires minimum platform version 27.0".
    platforms: [.macOS("27.0")],
    products: [
        .library(name: "MootIntentCore", targets: ["MootIntentCore"]),
    ],
    dependencies: [
        .package(name: "MootProductIdentity", path: "../../libs/MootProductIdentity"),
        .package(name: "AriaMcpKit", path: "../../kits/AriaMcpKit"),
        .package(name: "ServingLib", path: "../../libs/ServingLib"),
        .package(name: "LocusKit", path: "../../kits/LocusKit"),
        .package(name: "QueueKit", path: "../../kits/QueueKit"),
        .package(name: "SubstrateTypes", path: "../../libs/SubstrateTypes"),
    ],
    targets: [
        .target(
            name: "MootIntentCore",
            dependencies: [
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                .product(name: "AriaMCP", package: "AriaMcpKit"),
                .product(name: "ServingLib", package: "ServingLib"),
                .product(name: "LocusKit", package: "LocusKit"),
                .product(name: "QueueKit", package: "QueueKit"),
                .product(name: "SubstrateTypes", package: "SubstrateTypes"),
            ],
            path: "Sources/MootIntentCore"
        ),
        .testTarget(
            name: "MootIntentCoreTests",
            dependencies: [
                "MootIntentCore",
                .product(name: "AriaMCP", package: "AriaMcpKit"),
                .product(name: "ServingLib", package: "ServingLib"),
            ],
            path: "Tests/MootIntentCoreTests"
        ),
        // The spool's stamp-ordering tests, run against a real maildir in a
        // temp directory (the integration group, by path).
        .testTarget(
            name: "MootIntentKitIntegrationTests",
            dependencies: [
                "MootIntentCore",
                .product(name: "QueueKit", package: "QueueKit"),
                .product(name: "SubstrateTypes", package: "SubstrateTypes"),
            ],
            path: "Tests/Integration/MootIntentKitIntegrationTests"
        ),
    ]
)
