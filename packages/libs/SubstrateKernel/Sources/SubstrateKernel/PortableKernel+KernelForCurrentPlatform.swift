// PortableKernel+KernelForCurrentPlatform.swift: the default kernel factory and its arch tag.

import Foundation
import IntellectusLib

extension PortableKernel {
    /// Select the default kernel for the current platform by running `selectionPriority`
    /// through `selectKind` with the real predicates. Metal and NEON are never chosen here
    /// (see `isAdmitted`); request them with `kernel(of:)`. On arm64 this returns
    /// `SimdKernel`; on every other architecture it returns `ScalarKernel`. No AVX-512 or
    /// AVX2 kernel is wired in. `ScalarKernel` is always available.
    ///
    /// Telemetry: emits `substrate.kernel.backend_selected` via
    /// IntellectusLib when monitoring is enabled. When monitoring is
    /// OFF (the default), the emission is a short-circuited no-op —
    /// the payload autoclosure is never evaluated and no clock is
    /// read. No `substrate.kernel.fallback` metric is emitted.
    public static func kernelForCurrentPlatform() -> SubstrateKernel {
        // The kind is the first entry of `selectionPriority` that is available on this host and
        // admitted by the measured decisions (see `selectKind`, `isAvailable`, `isAdmitted`).
        // Metal and NEON are in the list but not admitted, so the default path never chooses them.
        let selected = kernel(of: selectKind(
            priority: selectionPriority,
            isAvailable: PortableKernel.isAvailable,
            isAdmitted: PortableKernel.isAdmitted))

        // Emit backend_selected telemetry. `ts` is read from `Date()` inside
        // the payload autoclosure below. The math engines do not read a clock;
        // this factory does. Monitoring is off by default, so the autoclosure
        // is not evaluated and no clock is read.
        //
        // The arch tag uses a compile-time string matching the Swift
        // conditional (#if arch(arm64)). This is stable — the tag never
        // changes at runtime for a given binary.
        Intellectus.report(.metric(
            name: "substrate.kernel.backend_selected",
            value: 1.0,
            tags: [
                "backend": selected.kind.rawValue,
                "arch": PortableKernel.currentArchTag,
            ],
            ts: Date().timeIntervalSince1970
        ))

        return selected
    }

    // MARK: - Internal helpers

    /// Compile-time-constant architecture tag for telemetry. Matches
    /// the Swift conditional that drives the kernel selection above.
    /// "arm64" on arm64, "x86_64" on x86_64, "other" elsewhere.
    static let currentArchTag: String = {
        #if arch(arm64)
        return "arm64"
        #elseif arch(x86_64)
        return "x86_64"
        #else
        return "other"
        #endif
    }()
}
