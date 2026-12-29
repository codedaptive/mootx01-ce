import Foundation

public struct RuntimeGeneration: Sendable {
    public let bytes: Data; public let stopReason: String; public let inputTokens: Int?; public let outputTokens: Int?
    /// Stores the result as given. `generate(request:session:)` checks that `inputTokens`
    /// is not negative and that `outputTokens`, when present, lies within
    /// 0...`maximumOutputTokens`. `bytes` and `stopReason` are passed through unchecked.
    public init(bytes: Data, stopReason: String, inputTokens: Int?, outputTokens: Int?) {
        self.bytes = bytes; self.stopReason = stopReason
        self.inputTokens = inputTokens; self.outputTokens = outputTokens
    }
}
