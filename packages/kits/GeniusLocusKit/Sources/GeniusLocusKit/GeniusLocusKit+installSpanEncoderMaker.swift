import Foundation

public extension GeniusLocusKit {

    func installSpanEncoderMaker(_ maker: SpanEncoderMaker?) async {
        spanEncoderMaker = maker
        await retryLaneOffActivation()
    }
}
