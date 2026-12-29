// PortableKernel.swift
//
// Portable kernel layer per cookbook § 4.4.
//
// The substrate's hot operations (Hamming-NN, OR-reduction,
// count-fold, SimHash) route to one of several backends selected by
// KernelKind:
//
//   - simd          (`import simd` over SIMD4<UInt64>; the arm64 default)
//   - neon          (NeonKernel: `import simd` over SIMD32<UInt8>; no intrinsics)
//   - metal         (GPU compute; explicit selection only, via kernel(of: .metal))
//   - avx512/avx2   (no implementation in this package; kernel(of:) returns scalar)
//   - scalar        (portable reference; the conformance gate baseline)
//
// All backends MUST produce bit-identical output for the
// substrate's documented inputs. Conformance is checked against the
// canonical vectors in docs/validation/substrate_math_performance/.
//
// This file defines the PortableKernel selection enum. The rest lives in:
//
//   - SubstrateKernel.swift, SubstrateKernel+Defaults.swift (the SubstrateKernel protocol and its defaults)
//   - ScalarKernel.swift (the ScalarKernel reference impl, always available)
//   - KernelKind.swift; PortableKernel+KernelForCurrentPlatform.swift, +KernelOf.swift, +TopKAgrees.swift (selector members)
//
// Backend specializations live in (NeonKernel+*.swift and SimdKernel+*.swift extend them):
//
//   PortableKernel-NEON.swift   (NeonKernel: import simd over SIMD32<UInt8>)
//   PortableKernel-SIMD.swift   (SimdKernel: import simd over SIMD4<UInt64>)
//   PortableKernel-Metal.swift  (MetalKernel: GPU compute)
//
// NEON and SIMD are compiled unconditionally. The Metal file is compiled only
// under `#if canImport(Metal)`. All three conform to the SubstrateKernel protocol.
// No AVX-512 or AVX2 file exists in this package; those kinds fall through to scalar.
//
// Used by:
//   § 4.4 cookbook   Portable kernel definition (this file)
//   § 5 cookbook     Fingerprint operations (consumer)
//   § 8 cookbook     OR-reduction, Hamming-NN (consumers)
//
// `isAvailable` stays in this file: it reads the private `metalAvailable` probe.

import Foundation
import SubstrateTypes
import IntellectusLib

// MARK: - Kernel selection

public enum PortableKernel {

    // MARK: - Runtime selection list

    /// Runtime selection order, highest preference first (SUBSTRATEKERNEL_SPEC §5.3):
    /// Metal, NEON, SIMD, Scalar. The explicit-only kinds (AVX-512, AVX2) are not in
    /// the list; they are reachable only through `kernel(of:)`.
    static let selectionPriority: [KernelKind] = [.metal, .neon, .simd, .scalar]

    /// Pure selector: the first kind in `priority` for which `isAvailable` and `isAdmitted`
    /// both hold, or `.scalar` when none does. The predicates are injected so the order and
    /// filter can be tested independently of the host. The order comes from `priority`, not
    /// from the enum's declaration order.
    static func selectKind(priority: [KernelKind],
                           isAvailable: (KernelKind) -> Bool,
                           isAdmitted: (KernelKind) -> Bool) -> KernelKind {
        // `isAdmitted` is evaluated first. It is a pure table lookup, and it is false for Metal
        // and NEON on every host, so the default factory never reaches `isAvailable(.metal)` and
        // never runs the Metal probe. Both predicates are pure, so the order changes the cost of
        // the walk, not its result.
        return priority.first(where: { isAdmitted($0) && isAvailable($0) }) ?? .scalar
    }

    /// Whether `kind` can run on this host. `.metal` is true only when a default Metal
    /// device exists (probed once, see `metalAvailable`). `.neon` is true on arm64 only.
    /// `.simd` and `.scalar` are true wherever this package builds. `.avx512` and `.avx2`
    /// are false: no kernel for either is implemented in this package.
    static func isAvailable(_ kind: KernelKind) -> Bool {
        switch kind {
        case .metal: return metalAvailable
        case .neon:
            #if arch(arm64)
            return true
            #else
            return false
            #endif
        case .simd, .scalar: return true
        case .avx512, .avx2: return false
        }
    }

    /// Whether the measured decisions admit `kind` into the default selection.
    /// Metal is not admitted: DECISION_PHASE_2_FINAL_SELECTION_2026-05-18 names no Metal
    /// kernel as the production choice for any op, and SUBSTRATEKERNEL_SPEC §5.4 declines
    /// Metal for float SimHash. NEON is not admitted: DECISION_HAMMING_BACKENDS_2026-05-17
    /// measured it 193x slower than SIMD for Hamming distance. SIMD is admitted on arm64
    /// only. Scalar is always admitted.
    static func isAdmitted(_ kind: KernelKind) -> Bool {
        switch kind {
        case .metal, .neon: return false
        case .simd:
            #if arch(arm64)
            return true
            #else
            return false
            #endif
        case .scalar: return true
        case .avx512, .avx2: return false
        }
    }

    /// Memoized Metal device probe. A `static let` initializes once per process and is
    /// thread-safe, so `MetalKernel()` (which compiles the Metal shader) runs at most once.
    private static let metalAvailable: Bool = {
        #if canImport(Metal)
        return MetalKernel() != nil
        #else
        return false
        #endif
    }()
}
