// swift-tools-version:6.2
//
// moot-math-speedtest — Swift port
//
// Five executables:
//   stress-test  — sweeps every (op, batch_size, mode) cell across
//                  the default kernels (scalar, simd; any other
//                  kernel by --kernel), producing structured JSON
//                  for hardware comparison
//   topk-bench   — sweeps K and N across `hamming_top_k`
//   ml-bench     — sweeps SubstrateML algorithms
//   catalog-bench — runs every conformance-gated cookbook primitive
//                   against its canonical vector workload
//   fdc-bench    — measures the production FDC classifier-v4 paths
//
// Depends on the conformance harness library for shared
// infrastructure (kernel_registry, Stats, JSON output schema).
// The harness library lives in
// docs/validation/substrate_math_performance/test-harness/swift/,
// where the conformance bins (gen-vectors, validate-vectors) also
// live. This split keeps bit-identity tests separate from speed
// tests but shares the registry of available backends.
//
// Tests: BenchPathsTests is the unit group. BenchFailureTests, which runs
// the built executables, is the integration group and is declared only
// when GROUP=integration.

import PackageDescription
import Foundation

let group = ProcessInfo.processInfo.environment["GROUP"]

var targets: [Target] = [
        // Default results-folder resolution, platform identity and the default
        // kernel sweep, shared by every executable; a library so BenchPathsTests
        // can import it. Harness supplies KernelRegistry for the default sweep.
        .target(
            name: "BenchPaths",
            dependencies: [
                .product(name: "Harness", package: "swift"),
                .product(name: "GeniusLocusReference", package: "GeniusLocusReference"),
            ]
        ),
        .testTarget(name: "BenchPathsTests", dependencies: ["BenchPaths"]),
        .executableTarget(
            name: "StressTest",
            dependencies: [
                "BenchPaths",
                .product(name: "Harness", package: "swift"),
                .product(name: "GeniusLocusReference", package: "GeniusLocusReference"),
            ]
        ),
        .executableTarget(
            name: "TopKBench",
            dependencies: [
                "BenchPaths",
                .product(name: "Harness", package: "swift"),
                .product(name: "GeniusLocusReference", package: "GeniusLocusReference"),
                // Jaccard metric variant benches the production
                // SubstrateTypes.Jaccard scan (no kernel op exists;
                // the product serves Jaccard from the brute-force
                // engine only).
                .product(name: "SubstrateTypes", package: "SubstrateTypes"),
            ]
        ),
        .executableTarget(
            name: "MLBench",
            dependencies: [
                "BenchPaths",
                .product(name: "Harness", package: "swift"),
                .product(name: "SubstrateTypes", package: "SubstrateTypes"),
                .product(name: "SubstrateML", package: "SubstrateML"),
                .product(name: "GeniusLocusKit", package: "GeniusLocusKit"),
            ]
        ),
        .executableTarget(
            name: "CatalogBench",
            dependencies: [
                "BenchPaths",
                .product(name: "Harness", package: "swift"),
            ]
        ),
        .executableTarget(
            name: "FDCBench",
            dependencies: [
                "BenchPaths",
                .product(name: "Harness", package: "swift"),
                .product(name: "LatticeLib", package: "LatticeLib"),
            ]
        ),
]
// moot-test exports GROUP for group runs and unsets it for unit, so a unit run never declares or compiles this target.
if group == "integration" {
    // Runs the built bench executables as subprocesses and pins how each one
    // ends on bad input and which kernels a default sweep writes. The
    // dependencies make the build produce them beside the test bundle, which
    // is where the tests look for them.
    targets.append(.testTarget(
        name: "BenchFailureTests",
        dependencies: ["MLBench", "TopKBench", "CatalogBench", "FDCBench", "StressTest", "BenchPaths"],
        path: "Tests/Integration/BenchFailureTests"
    ))
}

let package = Package(
    name: "moot-math-speedtest",
    platforms: [.macOS("27.0")],
    products: [
        .executable(name: "stress-test", targets: ["StressTest"]),
        .executable(name: "topk-bench",  targets: ["TopKBench"]),
        .executable(name: "ml-bench",    targets: ["MLBench"]),
        .executable(name: "catalog-bench", targets: ["CatalogBench"]),
        .executable(name: "fdc-bench", targets: ["FDCBench"]),
    ],
    dependencies: [
        .package(path: "../../../docs/validation/substrate_math_performance/test-harness/swift"),
        .package(path: "../../../docs/validation/substrate_math_performance/GeniusLocusReference"),
        .package(path: "../../../packages/libs/SubstrateTypes"),
        .package(path: "../../../packages/libs/SubstrateML"),
        .package(path: "../../../packages/libs/LatticeLib"),
        // decayed-projection cells (matrix_decayed_projection) time the
        // GeniusLocusKit maintenance pass.
        .package(path: "../../../packages/kits/GeniusLocusKit"),
    ],
    targets: targets
)
