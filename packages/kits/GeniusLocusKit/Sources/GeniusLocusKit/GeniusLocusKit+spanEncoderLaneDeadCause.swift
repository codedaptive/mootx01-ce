// GeniusLocusKit+spanEncoderLaneDeadCause.swift
//
// Whether the span-encoder lane is dead for this open, and why: the
// question every encode path asks before it reaches the model.

extension GeniusLocusKit {

    /// Why the span-encoder lane of `handle` is off for this open, or `nil`
    /// while it is live (or the estate has no encoder).
    func spanEncoderLaneDeadCause(for handle: EstateHandle) -> String? {
        (spanEncoders[handle] as? DeadSpanEncoderLane)?.cause
    }
}
