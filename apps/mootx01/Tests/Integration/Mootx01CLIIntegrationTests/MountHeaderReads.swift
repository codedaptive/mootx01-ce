// MountHeaderReads.swift
//
// The shared header-read spy: the held-database and held-lock suites
// (`MultiEstateMountHeldDatabaseTests`, `ServeMountsHeldDatabaseIntegrationTests`,
// `ServeMountsHeldLockIntegrationTests`) install it as `ServeMounts.databaseHeaderReadProbe`
// to record each path a mount's open reads.

#if os(macOS)
import Foundation

final class MountHeaderReads: @unchecked Sendable {
    private let lock = NSLock()
    private var paths: [URL] = []
    func record(_ path: URL) { lock.withLock { paths.append(path) } }
    var value: [URL] { lock.withLock { paths } }
}

#endif
