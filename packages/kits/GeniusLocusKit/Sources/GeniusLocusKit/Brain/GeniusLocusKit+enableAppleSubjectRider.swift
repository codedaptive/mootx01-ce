// GeniusLocusKit+enableAppleSubjectRider.swift
//
// The host-called enablement of the Apple miniLLM subject rider.

extension GeniusLocusKit {

    /// Enables the Apple subject rider for `handle`; the kit never calls it
    /// itself, and the mootx01 host calls it by default. Throws when the
    /// platform or the on-device model is unavailable, with a reason the
    /// host can show.
    public func enableAppleSubjectRider(for handle: EstateHandle) throws {
        #if canImport(FoundationModels)
        guard #available(macOS 26.0, iOS 26.0, *) else {
            throw GeniusLocusKitError.underlyingEstateFailure(
                reason: "Apple subject rider requires macOS 26 / iOS 26")
        }
        guard MiniLLMSubjectProducer.isModelAvailable else {
            throw GeniusLocusKitError.underlyingEstateFailure(
                reason: "Apple subject rider: on-device model unavailable "
                    + "(Apple Intelligence disabled or model not downloaded)")
        }
        try registerSubjectProducer(MiniLLMSubjectProducer(), for: handle)
        #else
        throw GeniusLocusKitError.underlyingEstateFailure(
            reason: "Apple subject rider is unavailable on this platform "
                + "(FoundationModels framework absent); the Rust lane stays "
                + "dark awaiting a model")
        #endif
    }
}
