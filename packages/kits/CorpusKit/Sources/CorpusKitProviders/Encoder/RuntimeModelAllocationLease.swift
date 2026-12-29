// RuntimeModelAllocationLease.swift
//
// One ledger registration held for the lifetime of its native adapter.

import Foundation

/// Holds one ledger registration for exactly as long as its native adapter.
final class RuntimeModelAllocationLease: @unchecked Sendable {
    private let id: String
    private let releaseAllocation: RuntimeModelAccountingContext.Release
    private let lock = NSLock()
    private var released = false

    init(id: String, release: @escaping RuntimeModelAccountingContext.Release) {
        self.id = id
        self.releaseAllocation = release
    }

    private func claimRelease() -> (String, RuntimeModelAccountingContext.Release)? {
        lock.lock()
        guard !released else { lock.unlock(); return nil }
        released = true
        lock.unlock()
        return (id, releaseAllocation)
    }

    func release() async {
        guard let (id, releaseAllocation) = claimRelease() else { return }
        await releaseAllocation(id)
    }

    deinit {
        guard let (id, releaseAllocation) = claimRelease() else { return }
        Task { await releaseAllocation(id) }
    }
}
