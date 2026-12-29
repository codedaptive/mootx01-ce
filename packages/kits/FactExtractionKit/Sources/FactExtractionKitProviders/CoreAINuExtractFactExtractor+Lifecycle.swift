import ModelRuntimeKit

#if os(macOS)
extension CoreAINuExtractFactExtractor {
    /// The number of mootai children started so far. Each one compiles the asset
    /// from its paths, so the runtime re-verifies the package after a new one.
    public func loadGeneration() async -> UInt64 {
        await child.childLaunches()
    }

    /// Called by the shared runtime only after its last request releases the
    /// package. The mootai child stops hosting the extractor, which returns its
    /// memory at that child's next start, and exits when it hosts nothing else.
    public func unload() async {
        let arguments = configuration.workerArguments
        await child.host { if $0.workerArguments == arguments { $0.workerArguments = nil } }
        child.removeMemoryOwner(TinyExtractionOperation.model)
        await child.stopIfUnused()
    }

    /// Child RSS is separate from the parent's allocation and can be
    /// unavailable. It is reported only while this extractor is the child's
    /// memory owner (`MootAIChild.residentBytes`). The method is `nonisolated`,
    /// so the sample never waits on this extractor's actor, which may be busy
    /// in `unload`, `extract` or `generatePrompt`; and the read does not wait on
    /// the child's actor. Neither inference nor a stop in progress delays it
    /// (ruling S-173).
    public nonisolated func workerResidentBytes() async -> Int64? {
        child.residentBytes(owner: TinyExtractionOperation.model)
    }

    /// Stop hosting the extractor in the mootai child by unloading it.
    public func shutdown() async {
        await unload()
    }
}
#endif
