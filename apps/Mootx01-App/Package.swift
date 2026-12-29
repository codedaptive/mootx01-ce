// swift-tools-version:6.2

import PackageDescription

let package = Package(
    name: "Mootx01-App",
    platforms: [.macOS("27.0")],
    products: [
        .library(name: "MootCommunityGateway", targets: ["MootCommunityGateway"]),
        .library(name: "MootCommunityUI", targets: ["MootCommunityUI"]),
        .library(name: "MootCommunityUITestSupport", targets: ["MootCommunityUITestSupport"]),
    ],
    dependencies: [
        // The gateway and UI read the shared identity constants. The package is
        // shared between editions and the Community daemon package links it too.
        // COMMUNITY_BACKPORT.md bars Pro or Enterprise product identity; the chain
        // reads no Pro or Enterprise identifier from this package.
        .package(name: "MootProductIdentity", path: "../../packages/libs/MootProductIdentity"),
        .package(name: "AriaMcpKit", path: "../../packages/kits/AriaMcpKit"),
        .package(name: "ServingLib", path: "../../packages/libs/ServingLib"),
    ],
    targets: [
        .target(
            name: "MootCommunityGateway",
            dependencies: [
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                .product(name: "AriaMCPWire", package: "AriaMcpKit"),
                // DaemonOperationReplayPolicy reads which operations the
                // provider declares read-only, and FirstPartyProviderClientContract
                // reads the compatibility tuple it validates the handshake
                // against. Both come from FirstPartyProviderCatalog. The
                // Enterprise manifest already carries both products.
                .product(name: "AriaMCP", package: "AriaMcpKit"),
                .product(name: "ServingLib", package: "ServingLib"),
            ],
            path: "Sources/MootCommunityGateway"
        ),
        .target(
            name: "MootCommunityUI",
            dependencies: [
                "MootCommunityGateway",
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
                .product(name: "ServingLib", package: "ServingLib"),
            ],
            path: "Sources/MootCommunityUI"
        ),
        .target(
            name: "MootCommunityUITestSupport",
            dependencies: [
                "MootCommunityGateway",
                "MootCommunityUI",
                .product(name: "AriaMCPWire", package: "AriaMcpKit"),
                .product(name: "ServingLib", package: "ServingLib"),
            ],
            path: "Tests/MootCommunityUITestSupport"
        ),
        .testTarget(
            name: "CommunityBoundaryTests",
            dependencies: [
                "MootCommunityUI",
                "MootCommunityGateway",
                .product(name: "ServingLib", package: "ServingLib"),
            ],
            path: "Tests/CommunityBoundaryTests"
        ),
        // Community tests that read the shipped CommunityApp strings table or a
        // frozen community-1.1 contract fixture from disk, or create and resolve
        // bookmarks to real temporary folders: real files, so integration.
        .testTarget(
            name: "CommunityBoundaryIntegrationTests",
            dependencies: [
                "MootCommunityUI",
                "MootCommunityGateway",
                .product(name: "ServingLib", package: "ServingLib"),
            ],
            path: "Tests/Integration/CommunityBoundaryIntegrationTests"
        ),
    ]
)
