// swift-tools-version:6.2
import PackageDescription
import Foundation

// moot-bridge — a bridging MCP memory server.
//
// An AI client launches THIS process as its single memory MCP server. The bridge
// then mirrors each call the primary's verbMap names as a write to the other
// configured backend (MemPalace AND mootx01), after the primary has replied, and
// serves every READ from whichever backend is currently PRIMARY. The AI can
// flip the primary mid-session with a single bridge-owned tool call
// (`bridge_set_primary`), no restart required.
//
// Dependencies: the package declares only the in-repo IntellectusLib and
// ObserverSink, and inherits the 13 third-party pins they carry (see
// Package.resolved); it adds no third-party dependency of its own. Config is
// JSON, decoded via Foundation Codable (no YAML parser). The two in-repo
// library deps supply the metrics path:
// the bridge emits its real per-backend latency series and its one secondary-failure
// total through IntellectusLib into ObserverSink's PersistenceStatsSink (the
// `--stats-store` option), so moot-mgr can dashboard a live bridge session. Layering
// is correct (this tool is downstream of both libs).
//
// Platform floor: macOS 27.0 / swift-tools 6.2 — matches the
// IntellectusLib / ObserverSink floors this tool depends on, and the
// project-wide AI-capable OS floor.
let group = ProcessInfo.processInfo.environment["GROUP"]

var targets: [Target] = [
    .executableTarget(
        name: "moot-bridge",
        dependencies: [
            "IntellectusLib",
            "ObserverSink",
        ],
        path: "Sources/moot-bridge"
    ),
    // ObserverSink is listed here because BridgeStatsFlagTests imports it directly
    // (it opens the StatsStore to check the run's monitoring flag
    // and final snapshot). A direct import must be a declared dependency, not one
    // resolved transitively through the executable target.
    .testTarget(
        name: "moot-bridgeTests",
        dependencies: ["moot-bridge", "ObserverSink"],
        path: "Tests/moot-bridgeTests"
    ),
]
// Validation group: a measurement against a target (bridge RSS on a 64 MiB frame);
// moot-test exports GROUP for group runs and unsets it for unit, so a unit run never declares or compiles this target.
if group == "validation" {
    targets.append(.testTarget(
        name: "moot-bridgeValidationTests",
        dependencies: ["moot-bridge"],
        path: "Tests/Validation/moot-bridgeValidationTests"
    ))
}
if group == "integration" {
    targets.append(.testTarget(
        name: "moot-bridgeIntegrationTests",
        dependencies: ["moot-bridge"],
        path: "Tests/Integration/moot-bridgeIntegrationTests",
        resources: [.copy("Fixtures")]
    ))
}

let package = Package(
    name: "moot-bridge",
    platforms: [.macOS("27.0")],
    products: [
        .executable(name: "moot-bridge", targets: ["moot-bridge"]),
    ],
    dependencies: [
        .package(path: "../../packages/libs/IntellectusLib"),
        .package(path: "../../packages/libs/ObserverSink"),
    ],
    targets: targets
)
