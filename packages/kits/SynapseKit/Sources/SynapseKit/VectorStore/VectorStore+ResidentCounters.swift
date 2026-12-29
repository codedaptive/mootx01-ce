// VectorStore+ResidentCounters.swift
// Resident-store counters exposed for test assertions.

extension VectorStore {

    /// Appends that had to copy a resident buffer because another holder
    /// still referenced it (DEBUG test instrumentation; 0 outside DEBUG).
    var residentAppendCopyCount: Int {
        get async {
            #if DEBUG
            return await arrayStore?.deferredAppendCopyCountForTesting() ?? 0
            #else
            return 0
            #endif
        }
    }

    /// Number of on-disk sidecar writes performed by the resident store in
    /// this VectorStore's lifetime.
    ///
    /// Returns 0 when there is no sidecar (memory-only store). Exposed for
    /// test assertions only — the import-scale regression test asserts a
    /// bulk ingest of N vectors costs O(batches) sidecar writes, not O(N).
    var sidecarWriteCount: Int {
        get async { retiredSidecarWriteCount + (await arrayStore?.sidecarWriteCount ?? 0) }
    }
}
