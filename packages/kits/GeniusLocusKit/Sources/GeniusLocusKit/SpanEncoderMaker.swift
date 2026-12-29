import Foundation
import CorpusKit

public typealias SpanEncoderMaker =
    @Sendable (EncoderModelSpec, ComputePlacement.Unit, URL, Int) async throws -> any SpanEncoder
