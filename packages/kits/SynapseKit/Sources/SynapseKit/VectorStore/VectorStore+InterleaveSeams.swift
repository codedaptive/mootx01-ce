// VectorStore+InterleaveSeams.swift
// Test-only install and write-mirror interleave seams, and the write-mirror turn.

extension VectorStore {

    /// Test-only: arm the one-shot install interleave seam at `site`. The
    /// next rebuild attempt (`.rebuild`), query-path load (`.load`) or query-path
    /// build of the exact float index (`.exactBuild`) runs `hook` between its
    /// table read and its install. Internal; tests reach it
    /// through `@testable import`.
    func _armHNSWInstallInterleave(
        at site: HNSWInstallSite,
        _ hook: @escaping @Sendable (VectorStore) async throws -> Void
    ) {
        hnswInstallInterleave = (site: site, hook: hook)
    }

    /// Run and clear the armed install interleave seam when it names `site`;
    /// otherwise do nothing. Nothing arms the seam outside tests.
    func _runHNSWInstallInterleave(at site: HNSWInstallSite) async throws {
        guard let armed = hnswInstallInterleave, armed.site == site else { return }
        hnswInstallInterleave = nil
        try await armed.hook(self)
    }

    /// Test-only: arm the one-shot write-mirror interleave seam at `site`. The
    /// next `addPayload` that reaches `site` runs `hook` there. Internal;
    /// tests reach it through `@testable import`.
    func _armWriteMirrorInterleave(
        at site: WriteMirrorSite,
        _ hook: @escaping @Sendable (VectorStore) async throws -> Void
    ) {
        writeMirrorInterleave = (site: site, hook: hook)
    }

    /// Run and clear the armed write-mirror interleave seam when it names
    /// `site`; otherwise do nothing. Nothing arms the seam outside tests.
    func _runWriteMirrorInterleave(at site: WriteMirrorSite) async throws {
        guard let armed = writeMirrorInterleave, armed.site == site else { return }
        writeMirrorInterleave = nil
        try await armed.hook(self)
    }

    /// How many single-row writes are waiting for the write-mirror turn.
    /// Internal test probe: a test that starts a second write from inside the
    /// first one's mirror waits on this rather than on a timer.
    func _writeMirrorTurnWaiterCount() -> Int {
        writeMirrorTurnWaiters.count
    }

    /// Take the write-mirror turn, waiting behind every mirror that asked
    /// for it first.
    func _acquireWriteMirrorTurn() async {
        guard writeMirrorTurnHeld else {
            writeMirrorTurnHeld = true
            return
        }
        await withCheckedContinuation { continuation in
            writeMirrorTurnWaiters.append(continuation)
        }
    }

    /// Hand the write-mirror turn to the first waiting mirror, or free it
    /// when none waits.
    func _releaseWriteMirrorTurn() {
        if writeMirrorTurnWaiters.isEmpty {
            writeMirrorTurnHeld = false
        } else {
            writeMirrorTurnWaiters.removeFirst().resume()
        }
    }
}
