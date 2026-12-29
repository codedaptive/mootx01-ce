import Foundation
import Synchronization
#if canImport(Darwin)
import Darwin
#elseif canImport(Glibc)
import Glibc
#endif

extension ResidentArrayStore {
    private static let sidecarTempToken = UUID().uuidString
        .replacingOccurrences(of: "-", with: "").lowercased()
    private static let sidecarTempSequence = Atomic<UInt64>(0)

    /// Other stores or processes may write the same sidecar. The PID and
    /// process token separate processes, and the atomic sequence separates
    /// calls across actors without depending on actor-local serialisation.
    static func sidecarTempURL(_ url: URL) -> URL {
        url.deletingLastPathComponent().appendingPathComponent(
            "\(url.lastPathComponent).\(getpid()).\(sidecarTempToken).\(sidecarTempSequence.wrappingAdd(1, ordering: .relaxed).newValue).tmp")
    }

    /// Select the legacy temp or a recognised other-PID temp whose probe fails.
    /// Own-PID temps stay regardless of token, protecting other actors' writes.
    static func shouldDiscardTemp(
        named candidate: String, besideSidecarNamed sidecarName: String,
        ownPid: UInt32, processIsAlive: (UInt32) -> Bool
    ) -> Bool {
        if candidate == "\(sidecarName).tmp" {
            // Deletes the legacy fixed-name temp exactly as pre-fix readers do,
            // so a pre-fix writer is exposed to it no more than to another pre-fix reader.
            return true
        }
        guard candidate.hasPrefix("\(sidecarName).") else { return false }
        let fields = candidate.dropFirst(sidecarName.count + 1)
            .split(separator: ".", omittingEmptySubsequences: false)
        guard fields.count == 4 else { return false }
        guard fields[3] == "tmp",
              let pid = UInt32(fields[0]), pid > 0,
              fields[0].utf8.allSatisfy({ "0123456789".utf8.contains($0) }),
              fields[1].utf8.count == 32,
              fields[1].utf8.allSatisfy({ "0123456789abcdef".utf8.contains($0) }),
              !fields[2].isEmpty,
              fields[2].utf8.allSatisfy({ "0123456789".utf8.contains($0) }) else { return false }
        guard pid != ownPid else { return false }
        return !processIsAlive(pid)
    }

    /// Unrepresentable PIDs and permission-denied probes conservatively stay alive.
    static func processIsAlive(_ pid: UInt32) -> Bool {
        #if canImport(Darwin) || canImport(Glibc)
        guard pid <= UInt32(Int32.max) else { return true }
        return kill(pid_t(pid), 0) == 0 || errno == EPERM
        #else
        return true
        #endif
    }

    /// Reads and missing-sidecar loads attempt to remove only files or symlinks:
    /// the legacy fixed-name temp and recognised other-PID temps whose liveness
    /// probe returns false. Directories, own-PID and unrecognised entries stay;
    /// filesystem errors are ignored. Without Darwin/Glibc, removal is skipped.
    static func discardStaleTemp(beside url: URL) {
        guard let entries = try? FileManager.default.contentsOfDirectory(
            at: url.deletingLastPathComponent(), includingPropertiesForKeys: nil
        ) else { return }
        for entry in entries where shouldDiscardTemp(
            named: entry.lastPathComponent, besideSidecarNamed: url.lastPathComponent,
            ownPid: UInt32(getpid()), processIsAlive: processIsAlive
        ) {
            #if canImport(Darwin) || canImport(Glibc)
            _ = unlink(entry.path)
            #endif
        }
    }

    /// Read and parse a .vec sidecar file, returning a ResidentVectorArray.
    ///
    /// Uses `Data(contentsOf:options:.mappedIfSafe)` on Apple platforms,
    /// which memory-maps the file read-only. Falls back to a heap read if
    /// mmap is unavailable. Both produce bit-identical arrays (arch spec §4.3).
    static func readSidecar(from url: URL) throws -> (ResidentVectorArray, GenerationStamp) {
        discardStaleTemp(beside: url)
        // .mappedIfSafe uses mmap when the OS supports it; otherwise it
        // reads into a heap buffer. The resulting Data has the same bytes
        // either way — mmap is transparent to the caller.
        let data = try Data(contentsOf: url, options: .mappedIfSafe)
        return try parseSidecar(data)
    }
}
