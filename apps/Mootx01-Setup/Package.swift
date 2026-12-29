// swift-tools-version:6.2
//
// Mootx01-Setup — post-install setup assistant for the macOS .pkg installer.
//
// A minimal single-window SwiftUI app that detects installed MCP clients,
// lets the user select which ones to wire, and runs the install. Launched by
// the .pkg postinstall script; also usable standalone.
//
// Model layer is MootInstallerCore (from apps/mootx01), which already has
// the full client registry, detection, and config-merge engine. This app is
// a thin SwiftUI projection of that API.
//
// This package declares only in-repo path dependencies (../mootx01 and
// ../../packages/libs/MootProductIdentity). Third-party packages arrive
// through them and are pinned in Package.resolved; swift-crypto is one:
// MootInstallerCore -> AriaMCP (AriaMcpKit) -> GeniusLocusKit -> CorpusKit,
// which depends on Crypto (swift-crypto). That is the declared target graph;
// no built binary was checked.

import PackageDescription

let package = Package(
    name: "Mootx01-Setup",
    defaultLocalization: "en",
    // Platform floor matches apps/mootx01 (MootInstallerCore lives in that
    // package and inherits its platform constraint).
    platforms: [
        .macOS("27.0"),
    ],
    dependencies: [
        .package(name: "mootx01", path: "../mootx01"),
        // MootProductIdentity: the one spelling of the product's Application
        // Support folder. The setup assistant reads the resident daemon's port
        // file from that configuration directory; nothing else locates it.
        .package(name: "MootProductIdentity", path: "../../packages/libs/MootProductIdentity"),
    ],
    targets: [
        .executableTarget(
            name: "Mootx01Setup",
            dependencies: [
                .product(name: "MootInstallerCore", package: "mootx01"),
                .product(name: "MootProductIdentity", package: "MootProductIdentity"),
            ],
            path: "Sources/Mootx01Setup",
            resources: [.process("Resources")]
        ),
        // Covers convergence targeting, depth groups, outcomes, localized
        // messages, and resource-bundle location. Tests the executable target
        // directly, since SPM makes it testable when a test target depends on
        // it; a library target for the logic would be ceremony.
        .testTarget(
            name: "Mootx01SetupTests",
            dependencies: [
                "Mootx01Setup",
                .product(name: "MootInstallerCore", package: "mootx01"),
            ],
            path: "Tests/Mootx01SetupTests"
        ),
    ]
)
