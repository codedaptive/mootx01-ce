// GeniusLocusKit+watchedSpanEncoder.swift
//
// A span encoder wrapped in a `SpanEncoderLaneWatch` for the lane of one
// open of an estate: it refuses to encode once the lane is dead, and turns
// the lane off on a lane-fatal error.

import CorpusKit

extension GeniusLocusKit {

    /// `encoder` watched for the lane of `handle`: an encoding begun while
    /// the lane is dead throws `EncoderError.modelDead` with the lane's
    /// cause and never reaches `encoder`, and a lane-fatal error thrown by
    /// its encodings turns the lane off, for the open whose generation the
    /// caller read as `openGeneration` (before its first await) only, so a
    /// late error from an earlier open never turns a later open's lane off.
    /// An encoder this open's lane already watches (a watch made for
    /// `handle` and `openGeneration`) is returned unchanged, so a call site
    /// may watch an encoder whatever its source; a watch made for another
    /// estate or an earlier open is watched again for this one, since the
    /// dead lane is a state of one open (GENIUSLOCUSKIT_SPEC, the dead lane).
    func watchedSpanEncoder(
        _ encoder: any SpanEncoder, for handle: EstateHandle, openGeneration: UInt64?
    ) -> any SpanEncoder {
        if let watch = encoder as? SpanEncoderLaneWatch,
            watch.handle == handle, watch.openGeneration == openGeneration
        {
            return encoder
        }
        let spec = encoder.spec
        return SpanEncoderLaneWatch(
            base: encoder, deadCause: { [weak self] in await self?.spanEncoderLaneDeadCause(for: handle) },
            onFatal: { [weak self] error in
                await self?.turnSpanEncoderLaneOff(
                    for: handle, openGeneration: openGeneration, spec: spec,
                    cause: Self.spanEncoderLaneCause(step: "encode", error))
            },
            handle: handle, openGeneration: openGeneration)
    }
}
