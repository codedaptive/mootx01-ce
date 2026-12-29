import CorpusKit

extension GeniusLocusKit {

    /// Turn the span-encoder lane of `handle` off for the rest of the open
    /// whose generation was read as `openGeneration`: register the dead-lane
    /// marker for `spec` and `cause`, drop the rerank stage and the bulk
    /// lanes' encoder, and write one warning. Does nothing for a closed
    /// handle, for a later open of the same handle (a stale report), or when
    /// the lane is already off.
    func turnSpanEncoderLaneOff(
        for handle: EstateHandle, openGeneration: UInt64?, spec: EncoderModelSpec, cause: String
    ) {
        guard registry[handle] != nil, isSameOpen(handle, openGeneration),
              spanEncoderLaneDeadCause(for: handle) == nil else { return }
        spanEncoders[handle] = DeadSpanEncoderLane(spec: spec, cause: cause)
        spanRerankSources[handle] = nil
        bulkSpanEncoders[handle] = nil
        // A recall's cached fetch never outlives this change.
        bumpRecallGeneration(handle)
        GLKLog.kit.warning(
            "encoder: \(spec.modelID, privacy: .public) lane off, \(cause, privacy: .public); recall runs lexical-only until the estate reopens (estate: \(handle.estateUUID, privacy: .public))"
        )
    }
}
