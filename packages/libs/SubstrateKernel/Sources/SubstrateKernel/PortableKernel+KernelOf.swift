// PortableKernel+KernelOf.swift: the explicit kernel selector.

extension PortableKernel {
    /// Explicit kernel selector for the conformance test harness.
    /// The harness runs every kernel against the same inputs and
    /// compares output bit-for-bit.
    public static func kernel(of kind: KernelKind) -> SubstrateKernel {
        switch kind {
        case .scalar: return ScalarKernel()
        case .simd:   return SimdKernel()
        case .neon:
            // NeonKernel is written against Swift's `import simd` (no
            // arm_neon.h intrinsics). PortableKernel-NEON.swift imports simd
            // unconditionally, so this module builds only where simd exists.
            return NeonKernel()
        case .metal:
            // MetalKernel requires the Metal framework and a default GPU.
            // The MetalKernel? initializer returns nil on any setup failure;
            // the usual cause is no default device (CI without GPU,
            // virtualization). Fall through to scalar in that case.
            #if canImport(Metal)
            if let k = MetalKernel() { return k }
            return ScalarKernel()
            #else
            return ScalarKernel()
            #endif
        case .avx512, .avx2:
            // No AVX-512 or AVX2 kernel is implemented in this package; the reference
            // build falls through to scalar. `.simd` is the portable SIMD path via
            // `import simd` and the recommended kernel on aarch64.
            return ScalarKernel()
        }
    }
}
