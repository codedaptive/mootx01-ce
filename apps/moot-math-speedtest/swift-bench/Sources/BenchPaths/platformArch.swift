// BenchPaths/platformArch.swift
//
// The platform.arch token every Swift bench writes into its results. It lives
// in the BenchPaths library so each executable and the test target share one
// definition.

/// The `platform.arch` token for this binary's compile target, in the
/// SCHEMA.md spelling: `aarch64` on arm64, `x86_64` on x86_64, `unknown`
/// otherwise.
///
/// This is the same token Rust's `std::env::consts::ARCH` reports on the same
/// host, so a Swift row and a Rust row for one machine carry one value. The
/// value comes from the compile target rather than from uname, because uname
/// reports the machine string (`arm64` on Apple Silicon), which is not the
/// SCHEMA.md spelling.
public func platformArch() -> String {
    #if arch(arm64)
    return "aarch64"
    #elseif arch(x86_64)
    return "x86_64"
    #else
    return "unknown"
    #endif
}
