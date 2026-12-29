// swift-tools-version:6.2
import PackageDescription

let package = Package(
    name: "ModelRuntimeKit",
    platforms: [.macOS("27.0"), .iOS("27.0")],
    products: [
        .library(name: "ModelRuntimeKit", targets: ["ModelRuntimeKit"]),
        .library(name: "ModelRuntimeKitProviders", targets: ["ModelRuntimeKitProviders"]),
        .library(name: "ModelRuntimeKitTestSupport", targets: ["ModelRuntimeKitTestSupport"]),
    ],
    dependencies: [
        .package(path: "../../libs/ContextDistillLib"),
        .package(path: "../../libs/SubstrateTypes"),
    ],
    targets: [
        .target(name: "ModelRuntimeKit", dependencies: [.product(name: "SubstrateTypes", package: "SubstrateTypes")], path: "Sources/ModelRuntimeKit"),
        .target(name: "ModelRuntimeKitProviders", dependencies: ["ModelRuntimeKit", .product(name: "ContextDistillLib", package: "ContextDistillLib")], path: "Sources/ModelRuntimeKitProviders"),
        .target(name: "ModelRuntimeKitTestSupport", dependencies: ["ModelRuntimeKit"], path: "Sources/ModelRuntimeKitTestSupport"),
        .testTarget(name: "ModelRuntimeKitTests", dependencies: ["ModelRuntimeKit", "ModelRuntimeKitProviders", "ModelRuntimeKitTestSupport"], path: "Tests/ModelRuntimeKitTests"),
        .testTarget(name: "ModelRuntimeKitIntegrationTests", dependencies: ["ModelRuntimeKit", "ModelRuntimeKitProviders", "ModelRuntimeKitTestSupport"], path: "Tests/Integration/ModelRuntimeKitIntegrationTests"),
        .testTarget(name: "ModelRuntimeKitValidationTests", dependencies: ["ModelRuntimeKit", "ModelRuntimeKitProviders", "ModelRuntimeKitTestSupport"], path: "Tests/Validation/ModelRuntimeKitValidationTests"),
    ])
