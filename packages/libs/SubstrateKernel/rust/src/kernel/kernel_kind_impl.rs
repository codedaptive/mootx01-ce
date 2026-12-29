// Inherent impl of `KernelKind`: CLI name parsing and stable names.

use super::*;

impl KernelKind {
    /// Parse a CLI flag value into a `KernelKind`. Returns None
    /// for unrecognized names. The set of recognized names is
    /// fixed (scalar, simd, neon, avx512, avx2) so the harness
    /// CLI stays identical across stable and nightly builds.
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "scalar" => Some(KernelKind::Scalar),
            "simd"   => Some(KernelKind::Simd),
            "neon"   => Some(KernelKind::Neon),
            "avx512" => Some(KernelKind::Avx512),
            "avx2"   => Some(KernelKind::Avx2),
            _ => None,
        }
    }

    /// Stable string name suitable for embedding in stress-test
    /// JSON output and CLI flag echoes.
    pub fn as_str(self) -> &'static str {
        match self {
            KernelKind::Scalar => "scalar",
            KernelKind::Simd   => "simd",
            KernelKind::Neon   => "neon",
            KernelKind::Avx512 => "avx512",
            KernelKind::Avx2   => "avx2",
        }
    }
}
