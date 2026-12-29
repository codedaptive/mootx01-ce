#if os(macOS)
import Foundation
import ModelRuntimeKit

extension MootAIChild: MootAIEncodeChannel {
    public func hostSpanEncoder(directory: URL) async {
        await host { $0.spanEncoder = directory }
    }

    public func hostPairScorer(directory: URL) async {
        await host { $0.pairScorer = directory }
    }
}
#endif
