#if os(macOS)
import CorpusKit
import Foundation
import ModelRuntimeKit
import Synchronization

final class ChildModelExchange: Sendable {
    let model: String
    let computeUnit: ComputePlacement.Unit
    let channel: any MootAIEncodeChannel
    private let status = Mutex<ModelLoadStatus?>(nil)

    init(model: String, computeUnit: ComputePlacement.Unit, channel: any MootAIEncodeChannel) {
        self.model = model
        self.computeUnit = computeUnit
        self.channel = channel
    }

    func placement() -> ComputePlacement? {
        ChildEncoderPlacement.placement(of: status.withLock { $0 })
    }

    func send(hosting: (any MootAIEncodeChannel) async -> Void,
              _ build: @escaping @Sendable (UInt64) -> MootAIProtocol.Request) async throws
        -> MootAIProtocol.Response {
        await hosting(channel)
        do {
            let response = try await channel.exchange(model: model, startUnit: computeUnit.modelComputeUnit,
                                                      packageID: nil, timeoutSeconds: 0, answersWork: false, build)
            status.withLock { $0 = response.loadState?.first { $0.model == model } }
            return response
        } catch {
            status.withLock { $0 = nil }
            throw ChildEncoderErrorMap.encoderError(error, model: model)
        }
    }
}
#endif
