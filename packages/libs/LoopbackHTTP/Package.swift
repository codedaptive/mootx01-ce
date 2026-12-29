// swift-tools-version:6.2
//
// LoopbackHTTP — a zero-dependency, loopback-pinned HTTP/1.1 server primitive.
//
// The MOOTx01 daemons share one audited socket implementation, rather than
// hand-rolled copies that could drift. The library wraps the system C socket API (libc / Darwin) only,
// with no external packages, per the kit dependency rules. It pins loopback in
// `listenLoopbackTCP`; `listenAnyTCP` takes a caller-chosen bind address. It
// owns HTTP/1.1 request parsing, buffered-response writing, and SSE framing.
//
// EDITION-NEUTRAL / AUTH-FREE INVARIANT (LOOPBACKHTTP_SPEC §6):
// no authentication policy or OAuth enforcement logic lives here. The library
// exposes convenience header accessors (`bearerToken`, `origin`) for consumers
// to read; accept/reject policy is composed ABOVE the transport. This keeps the
// same binary shipping unchanged in both editions.
//
// Platforms: macOS 27 / iOS 27 (Apple Silicon); also builds on Linux Swift via
// the Glibc import guard in POSIXSocket.swift.

import PackageDescription

let package = Package(
    name: "LoopbackHTTP",
    platforms: [
        .macOS("27.0"),
        .iOS("27.0"),
    ],
    products: [
        .library(name: "LoopbackHTTP", targets: ["LoopbackHTTP"]),
    ],
    targets: [
        .target(
            name: "LoopbackHTTP",
            path: "Sources/LoopbackHTTP"
        ),
        .testTarget(
            name: "LoopbackHTTPTests",
            dependencies: ["LoopbackHTTP"],
            path: "Tests/LoopbackHTTPTests"
        ),
        // Imports LoopbackHTTP without @testable, so it compiles only against the
        // public surface: every other test file uses @testable, which would hide a
        // dropped `public`. Its path is outside Tests/Integration, so it runs in the
        // unit group.
        .testTarget(
            name: "LoopbackHTTPPublicSurfaceTests",
            dependencies: ["LoopbackHTTP"],
            path: "Tests/LoopbackHTTPPublicSurfaceTests"
        ),
        .testTarget(
            name: "LoopbackHTTPIntegrationTests",
            dependencies: ["LoopbackHTTP"],
            path: "Tests/Integration/LoopbackHTTPIntegrationTests"
        ),
    ]
)
