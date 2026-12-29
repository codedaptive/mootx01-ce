// swift-tools-version:6.2
//
// Package.swift — IntellectusLib
//
// IntellectusLib is the substrate's self-report telemetry faculty.
// It is a zero-dependency LEAF library: it depends on nothing in the
// repo (Foundation only) so that the lowest substrate libs — SubstrateKernel,
// SubstrateLib, SubstrateML — can depend on it without introducing a
// layering cycle. It is the floor of the dependency tree.
//
// What lives here:
//   StatSample     — the telemetry datum (metric or estate event)
//   StatsSink      — protocol for receiving StatSample values
//   NoOpSink       — the default discard implementation
//   RecentWindowSink — bounded in-process window of recent samples
//   Intellectus    — global holder: installed sink + enabled flag
//   report(_:)     — autoclosure short-circuit emission API
//
// What does NOT live here:
//   Any transport, serialization, or observer.
//   Any substrate primitives (imported by higher kits, not here).
//   Any clock reads — all timestamps are caller-supplied.
//
// Design invariant: when monitoring is disabled (the default), the
// payload autoclosure is NEVER evaluated. The off-path cost is one
// Synchronization.Atomic<Bool> load + branch (lock-free).
// No allocation, no payload construction when disabled.
//
// Platform floor: macOS 27 / iOS 27, the project-wide AI-capable OS policy
// floor. It also covers Synchronization.Atomic, which needs macOS 15 / iOS 18.

import PackageDescription

let package = Package(
    name: "IntellectusLib",
    platforms: [
        .macOS("27.0"),
        .iOS("27.0"),
    ],
    products: [
        .library(
            name: "IntellectusLib",
            targets: ["IntellectusLib"]
        ),
    ],
    // Zero repo dependencies — this is the floor of the tree.
    targets: [
        .target(
            name: "IntellectusLib",
            path: "Sources/IntellectusLib"
        ),
        .testTarget(
            name: "IntellectusLibTests",
            dependencies: ["IntellectusLib"],
            path: "Tests/IntellectusLibTests"
        ),
    ]
)
