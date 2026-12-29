// BenchPathsTests/BenchPlatformTests.swift
//
// Pins the shared platformArch() token for the compile target.

import Foundation
import Testing
@testable import BenchPaths

@Suite("Bench platform identity")
struct BenchPlatformTests {

    /// platform.arch names the compile target in the SCHEMA.md spelling
    /// (`aarch64` on arm64, `x86_64` on x86_64). These match Rust's
    /// `std::env::consts::ARCH` for the same compile targets.
    @Test("platformArch names the compile target in schema spelling")
    func platformArchNamesTheCompileTargetInSchemaSpelling() {
        #if arch(arm64)
        #expect(platformArch() == "aarch64")
        #elseif arch(x86_64)
        #expect(platformArch() == "x86_64")
        #else
        #expect(platformArch() == "unknown")
        #endif
    }

}
