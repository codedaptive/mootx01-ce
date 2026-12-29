import CorpusKit
import GeniusLocusKit

public func unwatchedSpanEncoder(_ encoder: (any SpanEncoder)?) -> (any SpanEncoder)? {
    guard let watch = encoder as? SpanEncoderLaneWatch else { return encoder }
    return watch.base
}
