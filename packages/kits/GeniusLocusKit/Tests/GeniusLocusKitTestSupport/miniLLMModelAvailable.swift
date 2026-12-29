import GeniusLocusKit

#if canImport(FoundationModels)
public var miniLLMRuntimeAvailable: Bool {
    if #available(macOS 26.0, iOS 26.0, *) { return true }
    return false
}

/// Whether the Apple on-device model can answer on this machine: false below
/// macOS 26 / iOS 26, else `MiniLLMSubjectProducer.isModelAvailable`. A plain
/// Bool, so a Swift Testing `.enabled(if:)` trait can read it from a context
/// without an availability annotation.
public var miniLLMModelAvailable: Bool {
    if #available(macOS 26.0, iOS 26.0, *) {
        return MiniLLMSubjectProducer.isModelAvailable
    }
    return false
}
#endif
