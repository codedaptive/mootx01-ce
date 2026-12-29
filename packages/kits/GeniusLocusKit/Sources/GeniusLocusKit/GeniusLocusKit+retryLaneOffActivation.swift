extension GeniusLocusKit {
    func retryLaneOffActivation() async {
        for handle in registry.keys where spanEncoderLaneDeadCause(for: handle) == nil {
            guard await spanEncodeLaneOffReason(for: handle) != nil else { continue }
            await activateSpanEncoder(for: handle, seedIfAbsent: false)
        }
    }
}
