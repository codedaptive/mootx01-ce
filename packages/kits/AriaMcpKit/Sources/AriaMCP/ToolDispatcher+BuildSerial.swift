import Foundation

extension ToolDispatcher {
    // MARK: - Build serial derivation

    /// Derive a build serial from the running executable.
    ///
    /// ## Override
    ///
    /// If `MOOTX01_BUILD_SERIAL` is set and non-empty, it is returned
    /// verbatim. This lets test harnesses and CI inject a known serial
    /// without recompiling.
    ///
    /// ## Derived value
    ///
    /// When the env override is absent, the serial is computed from the
    /// executable file's modification time and byte count:
    ///
    ///   `<mtime-yyyyMMddHHmmss>/<8-hex-fingerprint>`
    ///
    /// The 8-hex fingerprint is the lower 32 bits of
    /// `mtime_seconds XOR file_size`, formatted as zero-padded lowercase
    /// hex. This is not a cryptographic hash — its purpose is purely
    /// build-identity: the value changes on every relink because the
    /// linker always updates the mtime and the output size varies with
    /// code changes. No large file read is performed; only filesystem
    /// metadata attributes are queried (O(1) syscall).
    ///
    /// On any error (unreadable exe path, missing attributes), falls
    /// back to `"unknown"` so the server still starts cleanly.
    public static func deriveBuildSerial() -> String {
        // 1. Env override wins unconditionally.
        let envOverride = ProcessInfo.processInfo.environment["MOOTX01_BUILD_SERIAL"] ?? ""
        if !envOverride.isEmpty { return envOverride }

        // 2. Derive from the running executable's mtime + size.
        let exePath = CommandLine.arguments[0]
        do {
            let attrs = try FileManager.default.attributesOfItem(atPath: exePath)
            guard let mtime = attrs[.modificationDate] as? Date,
                  let sizeNS = attrs[.size] as? NSNumber else {
                return "unknown"
            }
            let mtimeSecs = UInt64(max(0, mtime.timeIntervalSince1970))
            let fileSize = UInt64(sizeNS.uint64Value)

            // Compact mtime: yyyyMMddHHmmss in UTC (14 chars, sortable, human-readable).
            let fmt = DateFormatter()
            fmt.dateFormat = "yyyyMMddHHmmss"
            fmt.timeZone = TimeZone(identifier: "UTC")
            let compact = fmt.string(from: mtime)

            // 8-hex fingerprint: lower 32 bits of (mtime_seconds XOR file_size).
            // Changes on every relink (mtime advances; size varies with code delta).
            let fingerprint = UInt32(truncatingIfNeeded: mtimeSecs ^ fileSize)
            let hex = String(format: "%08x", fingerprint)

            return "\(compact)/\(hex)"
        } catch {
            return "unknown"
        }
    }
}
