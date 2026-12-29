// swift-tools-version:6.2

import PackageDescription
import Foundation

let group = ProcessInfo.processInfo.environment["GROUP"]

var targets: [Target] = [
    .target(
        name: "ServingLib",
        dependencies: [
            .product(name: "LoopbackHTTP", package: "LoopbackHTTP"),
            .product(name: "SubstrateKernel", package: "SubstrateKernel"),
        ],
        path: "Sources/ServingLib"
    ),
    .target(
        name: "ServingLibTestSupport",
        dependencies: ["ServingLib"],
        path: "Tests/ServingLibTestSupport"
    ),
    .testTarget(
        name: "ServingLibTests",
        dependencies: [
            "ServingLib",
            "ServingLibTestSupport",
            .product(name: "SubstrateKernel", package: "SubstrateKernel"),
        ],
        path: "Tests/ServingLibTests"
    ),
]

if group == "integration" {
    targets.append(.testTarget(
        name: "ServingLibIntegrationTests",
        dependencies: ["ServingLib", "ServingLibTestSupport"],
        path: "Tests/Integration/ServingLibIntegrationTests"
    ))
}

let package = Package(
    name: "ServingLib",
    platforms: [
        .macOS("27.0"),
        .iOS("27.0"),
    ],
    products: [
        .library(name: "ServingLib", targets: ["ServingLib"]),
    ],
    dependencies: [
        .package(path: "../LoopbackHTTP"),
        .package(path: "../SubstrateKernel"),
    ],
    targets: targets
)
