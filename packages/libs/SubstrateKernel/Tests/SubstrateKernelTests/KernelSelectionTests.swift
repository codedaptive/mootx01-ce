// KernelSelectionTests.swift
//
// The runtime kernel selection list. PortableKernel selects a kernel by
// walking a priority list in spec order (SUBSTRATEKERNEL_SPEC §5.3), dropping kinds that are
// unavailable on this host, dropping kinds not admitted by the measured decisions, and
// returning the first survivor. If nothing survives, the selection is .scalar.
//
// The pure selector (selectKind) is tested with injected predicates, so every vector is
// independent of the host. The production list and the real predicates are tested separately.
// The observable result must not change: Swift arm64 selects SimdKernel, and every other host
// selects ScalarKernel. AVX-512 and AVX2 never appear in the priority list (explicit-only kinds).
//
// Measured admission (why Metal and NEON are not admitted): DECISION_HAMMING_BACKENDS_2026-05-17
// measured NEON about 193x slower than SIMD and records a Metal dispatch floor near 70 us;
// DECISION_PHASE_2_FINAL_SELECTION_2026-05-18 names no Metal kernel as the production choice;
// SUBSTRATEKERNEL_SPEC §5.4 declines Metal for float SimHash.

import Testing
@testable import SubstrateKernel

@Suite("PortableKernel runtime selection")
struct KernelSelectionTests {

    /// True when this test binary runs on arm64, the only host where SimdKernel is selected.
    private static let isArm64: Bool = {
        #if arch(arm64)
        return true
        #else
        return false
        #endif
    }()

    /// Production priority list in spec order, as the contract states it.
    private static let specPriority: [KernelKind] = [.metal, .neon, .simd, .scalar]

    // MARK: - Pure selector vectors (injected predicates, host-independent)

    @Test("selectKind: all available and admitted returns the first element of the priority list")
    func allAvailableAndAdmittedReturnsFirst() {
        let kind = PortableKernel.selectKind(
            priority: Self.specPriority,
            isAvailable: { _ in true },
            isAdmitted: { _ in true })
        #expect(kind == .metal)
    }

    @Test("selectKind: first kind unavailable (admitted) returns the second")
    func firstUnavailableReturnsSecond() {
        let kind = PortableKernel.selectKind(
            priority: Self.specPriority,
            isAvailable: { $0 != .metal },
            isAdmitted: { _ in true })
        #expect(kind == .neon)
    }

    @Test("selectKind: first two kinds unavailable returns simd")
    func firstTwoUnavailableReturnsSimd() {
        let kind = PortableKernel.selectKind(
            priority: Self.specPriority,
            isAvailable: { $0 == .simd || $0 == .scalar },
            isAdmitted: { _ in true })
        #expect(kind == .simd)
    }

    @Test("selectKind: first kind available but not admitted is skipped")
    func availableButNotAdmittedIsSkipped() {
        let kind = PortableKernel.selectKind(
            priority: Self.specPriority,
            isAvailable: { _ in true },
            isAdmitted: { $0 != .metal })
        #expect(kind == .neon)
    }

    @Test("selectKind: only scalar available returns scalar")
    func onlyScalarAvailableReturnsScalar() {
        let kind = PortableKernel.selectKind(
            priority: Self.specPriority,
            isAvailable: { $0 == .scalar },
            isAdmitted: { _ in true })
        #expect(kind == .scalar)
    }

    @Test("selectKind: empty survivor set falls back to scalar")
    func emptySurvivorsFallBackToScalar() {
        let nothingAvailable = PortableKernel.selectKind(
            priority: Self.specPriority,
            isAvailable: { _ in false },
            isAdmitted: { _ in true })
        #expect(nothingAvailable == .scalar)

        let nothingAdmitted = PortableKernel.selectKind(
            priority: Self.specPriority,
            isAvailable: { _ in true },
            isAdmitted: { _ in false })
        #expect(nothingAdmitted == .scalar)
    }

    @Test("selectKind: the order of the priority argument decides, not the enum declaration order")
    func priorityArgumentOrderDecides() {
        let kind = PortableKernel.selectKind(
            priority: [.scalar, .simd],
            isAvailable: { _ in true },
            isAdmitted: { _ in true })
        #expect(kind == .scalar)
    }

    // MARK: - Production list

    @Test("selectionPriority is metal, neon, simd, scalar in spec order")
    func selectionPriorityMatchesSpecOrder() {
        #expect(PortableKernel.selectionPriority == [.metal, .neon, .simd, .scalar])
    }

    @Test("selectionPriority never contains avx512 or avx2 (explicit-only kinds)")
    func selectionPriorityExcludesExplicitOnlyKinds() {
        #expect(!PortableKernel.selectionPriority.contains(.avx512))
        #expect(!PortableKernel.selectionPriority.contains(.avx2))
    }

    // MARK: - Real predicates (host and measured decisions)

    @Test("isAdmitted: metal is not admitted (measured decision)")
    func metalNotAdmitted() {
        #expect(PortableKernel.isAdmitted(.metal) == false)
    }

    @Test("isAdmitted: neon is not admitted (measured decision)")
    func neonNotAdmitted() {
        #expect(PortableKernel.isAdmitted(.neon) == false)
    }

    @Test("isAdmitted: simd is admitted exactly on arm64")
    func simdAdmittedOnArm64Only() {
        #expect(PortableKernel.isAdmitted(.simd) == Self.isArm64)
    }

    @Test("isAdmitted: scalar is admitted")
    func scalarAdmitted() {
        #expect(PortableKernel.isAdmitted(.scalar) == true)
    }

    @Test("isAvailable: scalar is available")
    func scalarAvailable() {
        #expect(PortableKernel.isAvailable(.scalar) == true)
    }

    @Test("isAvailable: avx512 is not available")
    func avx512NotAvailable() {
        #expect(PortableKernel.isAvailable(.avx512) == false)
    }

    @Test("isAvailable: simd is available (SimdKernel compiles wherever this package builds)")
    func simdAvailable() {
        #expect(PortableKernel.isAvailable(.simd) == true)
    }

    @Test("isAvailable: neon is available exactly on arm64")
    func neonAvailableOnArm64Only() {
        #expect(PortableKernel.isAvailable(.neon) == Self.isArm64)
    }

    @Test("isAvailable: metal matches the Metal device probe (MetalKernel() != nil)")
    func metalAvailableMatchesProbe() {
        #if canImport(Metal)
        #expect(PortableKernel.isAvailable(.metal) == (MetalKernel() != nil))
        #else
        #expect(PortableKernel.isAvailable(.metal) == false)
        #endif
    }

    // MARK: - Factory

    @Test("avx512 kind is reported only when the AVX-512 Hamming path is live")
    func avx512KindOnlyWhenHammingPathIsLive() {
        // Swift has no AVX-512 kernel, so the explicit request returns the scalar backend.
        #expect(PortableKernel.kernel(of: .avx512).kind == .scalar)
    }

    @Test("kernelForCurrentPlatform: kind equals selectKind over the real predicates, and is simd on arm64, scalar elsewhere")
    func factoryMatchesRealSelection() async throws {
        try await GlobalTestLock.shared.withLock {
            let expected = PortableKernel.selectKind(
                priority: PortableKernel.selectionPriority,
                isAvailable: PortableKernel.isAvailable,
                isAdmitted: PortableKernel.isAdmitted)
            let kernel = PortableKernel.kernelForCurrentPlatform()
            #expect(kernel.kind == expected)
            #expect(kernel.kind == (Self.isArm64 ? .simd : .scalar))
        }
    }
}
