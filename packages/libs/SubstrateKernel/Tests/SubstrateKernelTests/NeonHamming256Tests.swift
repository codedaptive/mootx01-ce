// NeonHamming256Tests.swift
//
// Boundary tests for the 256-bit Hamming distance.
//
// NeonKernel computes each distance as a horizontal sum of 32 per-byte popcounts.
// The lanes are widened to UInt16 before the sum (NeonKernel.horizontalSum), because
// a UInt8 sum wraps modulo 256: a pair that differs in all 256 bits has every byte
// popcount 8 and a sum of 256, which would read back as 0. These tests pin the
// unwrapped value. Every kernel reachable on this host must return 256, 0, and 128
// for the vectors below, and every backend must agree with the scalar reference.
//
// The vectors are:
//   zero  = all four words 0
//   ones  = all four words UInt64.max
//   half  = words [UInt64.max, UInt64.max, 0, 0]
//
// Each @Test is parameterized over the kernel kinds reachable on this host, so a failure
// names the backend that produced the wrong value. The Metal case is present only when a
// default GPU exists and MetalKernel constructs; on a GPU-less host the argument list has
// three cases and the Metal case is absent (not silently replaced by a scalar fallback).

import Testing
@testable import SubstrateKernel
import SubstrateTypes

// MARK: - Fixtures

private let boundaryZero = Fingerprint256(block0: 0, block1: 0, block2: 0, block3: 0)
private let boundaryOnes = Fingerprint256(block0: .max, block1: .max, block2: .max, block3: .max)
private let boundaryHalf = Fingerprint256(block0: .max, block1: .max, block2: 0, block3: 0)

/// Kernel kinds whose backend is constructible on this host, in selection order.
/// `.metal` is listed only when `MetalKernel` constructs; `PortableKernel.kernel(of:)`
/// would otherwise return ScalarKernel under the name `.metal`, which would hide the gap.
private let boundaryReachableKinds: [KernelKind] = {
    var kinds: [KernelKind] = [.scalar, .simd, .neon]
    #if canImport(Metal)
    if MetalKernel() != nil { kinds.append(.metal) }
    #endif
    return kinds
}()

// MARK: - Tests

@Suite("256-bit Hamming boundary: no wrap at distance 256")
struct NeonHamming256Tests {

    @Test("hammingDistance256(zero, ones) is 256 on every reachable kernel",
          arguments: boundaryReachableKinds)
    func distance256IsNotWrapped(kind: KernelKind) {
        let kernel = PortableKernel.kernel(of: kind)
        #expect(kernel.kind == kind, "kernel(of: \(kind)) returned a \(kernel.kind) backend")
        #expect(kernel.hammingDistance256(boundaryZero, boundaryOnes) == 256,
                "\(kind): all-zero vs all-ones must be 256 bits apart; a value of 0 means the lane sum wrapped mod 256")
    }

    @Test("hammingDistanceBatch(zero, [ones, zero, half]) is [256, 0, 128] on every reachable kernel",
          arguments: boundaryReachableKinds)
    func batchDistanceIsNotWrapped(kind: KernelKind) {
        let kernel = PortableKernel.kernel(of: kind)
        #expect(kernel.kind == kind, "kernel(of: \(kind)) returned a \(kernel.kind) backend")
        let got = kernel.hammingDistanceBatch(probe: boundaryZero,
                                              candidates: [boundaryOnes, boundaryZero, boundaryHalf])
        #expect(got == [256, 0, 128],
                "\(kind): batch distances \(got); expected [256, 0, 128]")
    }

    @Test("hammingTopK(zero, [ones, half], k: 2) is [(1, 128), (0, 256)] on every reachable kernel",
          arguments: boundaryReachableKinds)
    func topKDistanceIsNotWrapped(kind: KernelKind) {
        let kernel = PortableKernel.kernel(of: kind)
        #expect(kernel.kind == kind, "kernel(of: \(kind)) returned a \(kernel.kind) backend")
        let got = kernel.hammingTopK(probe: boundaryZero,
                                     candidates: [boundaryOnes, boundaryHalf],
                                     k: 2)
        #expect(got.map(\.index) == [1, 0],
                "\(kind): top-K indices \(got.map(\.index)); expected [1, 0]")
        #expect(got.map(\.distance) == [128, 256],
                "\(kind): top-K distances \(got.map(\.distance)); expected [128, 256]")
    }
}
