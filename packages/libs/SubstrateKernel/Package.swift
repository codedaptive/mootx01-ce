// swift-tools-version:6.2
//
// Package.swift — SubstrateKernel
//
// SubstrateKernel is layer 2 of the four-package substrate split
// (I-30, cookbook v1.0 §20). Bandwidth-bound bit operations, the kernel
// dispatch surface, and the SHA-256 and HKDF-SHA256 primitives.
//
// What lives here (HARNESS_REFERENCE §6.2 SubstrateKernel placement):
//   PortableKernel backends: ScalarKernel (reference), SimdKernel
//     (`import simd`, SIMD4<UInt64>), NeonKernel (`import simd`,
//     SIMD32<UInt8>), and MetalKernel (GPU compute, explicit selection)
//   SimHash dispatch through the kernel protocol (the math is in
//     SubstrateTypes)
//   HammingNN top-K (bounded max-heap; HARNESS_REFERENCE §2.3 hamming_nn)
//   FloatVecOps (float-vector norm, normalise, dot, cosine) and
//     Int8Vec (symmetric int8 quantisation)
//   BitField (bitmap field extraction / masked-equals)
//   SHA-256 hash primitive (`SHA256`), consumed by SubstrateLib's AuditGate,
//     and HKDF-SHA256 (GrantHKDF)
//   Backend-selection telemetry through IntellectusLib
//
// What does NOT live here:
//   Pure types (those are in SubstrateTypes — incl. HLC + HLCGenerator)
//   Learning, graph algorithms, matrix updates (those are in
//   SubstrateML)
//   The AuditGate write gate (it validates against RowStateAutomaton,
//   so it lives in SubstrateLib, the orchestration layer; it *consumes*
//   this package's BitField + SHA256).
//
// Packages that depend on this one (see each Package.swift):
//   EngramLib, SubstrateLib (its AuditGate consumes BitField + SHA256),
//   SubstrateML, LatticeLib, LocusKit, SynapseKit, GeniusLocusKit, and
//   CorpusKit. The apps/mootx01 app target and the validation harness
//   packages also depend on it.
//

import PackageDescription

let package = Package(
    name: "SubstrateKernel",
    platforms: [
        .macOS("27.0"),
        .iOS("27.0"),
    ],
    products: [
        .library(
            name: "SubstrateKernel",
            targets: ["SubstrateKernel"]
        ),
    ],
    dependencies: [
        .package(path: "../SubstrateTypes"),
        // IntellectusLib is the substrate's zero-dep telemetry leaf.
        // Adding it here lets kernelForCurrentPlatform() emit the
        // backend_selected metric at the selection site.
        // Authority: in-repository dependency direction (a lib depends
        //            only on libs below it).
        // Layering: IntellectusLib has zero repo deps; this is strictly
        // downstream→upstream, no cycle.
        .package(path: "../IntellectusLib"),
    ],
    targets: [
        .target(
            name: "SubstrateKernel",
            dependencies: ["SubstrateTypes", "IntellectusLib"],
            path: "Sources/SubstrateKernel"
        ),
        .testTarget(
            name: "SubstrateKernelTests",
            dependencies: ["SubstrateKernel", "SubstrateTypes", "IntellectusLib"],
            path: "Tests/SubstrateKernelTests"
        ),
        // Integration group: the runner groups a test target by its path under Tests/Integration/.
        .testTarget(
            name: "SubstrateKernelIntegrationTests",
            dependencies: ["SubstrateKernel"],
            path: "Tests/Integration/SubstrateKernelIntegrationTests"
        ),
    ]
)
