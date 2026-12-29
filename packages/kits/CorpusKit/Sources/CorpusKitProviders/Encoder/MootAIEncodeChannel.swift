#if os(macOS)
import Foundation
import ModelRuntimeKit

public protocol MootAIEncodeChannel: Sendable {
    func exchange(model: String?, startUnit: ModelComputeUnit?, packageID: String?, timeoutSeconds: TimeInterval,
                  answersWork: Bool, _ build: @Sendable (UInt64) -> MootAIProtocol.Request) async throws
        -> MootAIProtocol.Response
    func hostSpanEncoder(directory: URL) async
    func hostPairScorer(directory: URL) async
}
#endif
