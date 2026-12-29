extension GeniusLocusKit {
    /// Why the span-encode lane cannot pay on `handle`: the estate is provisioned for the
    /// encoder and has a vector store, but no span encoder is registered or the lane is dead.
    /// Nil while the lane can pay, or while its prerequisite is absent.
    func spanEncodeLaneOffReason(for handle: EstateHandle) async -> String? {
        guard vectorStores[handle] != nil,
              (try? await provisionedEmbeddingProvider(for: handle)) == Self.encoderProviderID else { return nil }
        guard spanEncoderLaneDeadCause(for: handle) != nil || registeredSpanEncoder(for: handle) == nil else { return nil }
        return "no encoder"
    }
}
