// CodexConfigWriter.swift
//
// Codex-native memory: owner-only writes of Codex's config.toml.

import Foundation
#if canImport(Darwin)
import Darwin
#elseif canImport(Glibc)
import Glibc
#endif

/// Writes a user config file (currently: Codex's `~/.codex/config.toml`)
/// with owner-only POSIX permissions, closing the gap `CodexMemoryStore.secureWrite`
/// leaves for a plain-text payload:
///
///  - a file written for the first time is created at mode 0600 from the
///    moment it exists on disk;
///  - a rewrite of an EXISTING file never *widens* whatever mode the file
///    already had. `config.toml` can carry endpoints, tokens, or MCP server
///    definitions; a rewrite that loosens permissions the user left in
///    place would be worse than leaving the file alone. The new mode is always
///    `existingMode & 0o600` — a strict subset of both the prior mode and
///    0600, so it can only stay the same or get tighter.
///  - the temporary file used for the atomic rename is created via the raw
///    POSIX `open(2)` with `O_CREAT | O_EXCL` and the target mode passed
///    directly as the syscall's `mode` argument — NOT
///    `FileManager.createFile(atPath:contents:attributes:)`, which creates the
///    file and then applies `.posixPermissions` as a separate step, leaving a
///    window where the file is visible at 0644/0755. `open(2)`'s mode argument
///    has no such window: the kernel applies the mode as part of creating the
///    directory entry, and umask can only CLEAR bits from the requested mode
///    (0600 has no group/other bits to clear). There is no window, however
///    brief, where a world- or group-readable copy of the config (under either
///    its temporary or final name) exists on disk.
///  - the temp file is moved into place via the raw POSIX `rename(2)`,
///    which atomically replaces an existing destination in one syscall —
///    NOT `FileManager.moveItem` (which refuses to replace an existing
///    file, forcing a separate `removeItem` first and leaving a window,
///    however brief, with no `config.toml` on disk at all if the process
///    is killed between the two Foundation calls).
public enum CodexConfigWriter {
    /// Write `text` to `url`, creating parent directories as needed.
    /// See the type-level documentation for the permission semantics.
    public static func write(_ text: String, to url: URL) throws {
        let fm = FileManager.default
        try fm.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)

        // Never widen: a fresh file gets 0600 outright; an existing file's
        // mode is intersected with 0600 so group/other bits are always
        // dropped and no owner bit a narrower existing mode lacked is added
        // back. Masked against 0o7777 before the mode_t conversion so an
        // unexpected value in the attribute dictionary can never trap this
        // narrowing conversion (house style: no unguarded narrowing).
        let existingMode = (try? fm.attributesOfItem(atPath: url.path))?[.posixPermissions] as? NSNumber
        let targetMode: mode_t = existingMode
            .map { mode_t($0.intValue & 0o7777) & 0o600 } ?? 0o600

        let dir = url.deletingLastPathComponent()
        let tempURL = dir.appendingPathComponent(".\(url.lastPathComponent).\(UUID().uuidString).tmp")

        let fd = tempURL.path.withCString { cPath in
            open(cPath, O_WRONLY | O_CREAT | O_EXCL, targetMode)
        }
        guard fd >= 0 else {
            throw WriteError(path: tempURL.path, errno: errno)
        }

        do {
            try writeAll(Data(text.utf8), toFD: fd)
        } catch {
            close(fd)
            unlink(tempURL.path)
            throw error
        }
        close(fd)

        let renameResult = tempURL.path.withCString { fromPath in
            url.path.withCString { toPath in
                rename(fromPath, toPath)
            }
        }
        guard renameResult == 0 else {
            let savedErrno = errno
            unlink(tempURL.path)
            throw WriteError(path: url.path, errno: savedErrno)
        }
    }

    /// Write every byte of `data` to `fd`, looping over `write(2)` to
    /// handle short writes and retrying on `EINTR`.
    private static func writeAll(_ data: Data, toFD fd: Int32) throws {
        var totalWritten = 0
        try data.withUnsafeBytes { (buffer: UnsafeRawBufferPointer) in
            guard let base = buffer.baseAddress, buffer.count > 0 else { return }
            while totalWritten < buffer.count {
                // Module-qualified: an unqualified `write` here resolves to
                // an ambient instance method rather than the POSIX free
                // function pulled in by `import Darwin`/`import Glibc`.
                #if canImport(Darwin)
                let n = Darwin.write(fd, base.advanced(by: totalWritten), buffer.count - totalWritten)
                #elseif canImport(Glibc)
                let n = Glibc.write(fd, base.advanced(by: totalWritten), buffer.count - totalWritten)
                #endif
                if n < 0 {
                    if errno == EINTR { continue }
                    throw WriteError(path: "<fd \(fd)>", errno: errno)
                }
                totalWritten += n
            }
        }
    }
}
