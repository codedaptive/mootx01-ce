// KernelKind.swift: the kernel kinds the selector can name.

public enum KernelKind: String, Sendable {
    case scalar  = "scalar"
    case simd    = "simd"
    case neon    = "neon"
    case metal   = "metal"
    case avx512  = "avx512"
    case avx2    = "avx2"
}
