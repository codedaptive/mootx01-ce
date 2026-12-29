// VectorStore+SelectIndex.swift
// Active binary index selection.

import OSLog

extension VectorStore {

    /// Select the active DenseIndex based on the current live binary count.
    ///
    /// Called after every write that changes `liveBinaryCount` and after
    /// index build. No-ops when the correct index is already active.
    ///
    /// Policy:
    ///   liveBinaryCount < mihThreshold  → BruteForceIndex
    ///   liveBinaryCount >= mihThreshold → MIHIndex
    ///
    /// Both indexes are always kept in sync (via addPayload / remove /
    /// destroyAllVectors). The swap is purely a routing decision — no
    /// index needs to be rebuilt on promotion/demotion.
    ///
    /// Uses `isMIHActive` to track the current state because comparing
    /// `any DenseIndex` existentials directly is not supported in Swift.
    func _selectIndex() {
        let count = liveBinaryCount
        let threshold = mihThreshold
        let useMIH = count >= threshold
        if useMIH && !isMIHActive {
            hotIndex = mihIndex
            isMIHActive = true
            log.info("VectorStore: promoted to MIHIndex (liveBinaryCount=\(count), threshold=\(threshold))")
        } else if !useMIH && isMIHActive {
            hotIndex = bruteForceIndex
            isMIHActive = false
            log.info("VectorStore: demoted to BruteForceIndex (liveBinaryCount=\(count), threshold=\(threshold))")
        }
        // No-op when already on the correct index.
    }

    /// Publish an in-flight deferred-index burst, if any, so the resident
    /// index holds every appended vector before a delete tombstones against it.
    func _publishDeferredIfDirty() async throws {
        if deferredIndexDirty { try await publishResidentIndex() }
    }
}
