#if os(macOS)
import Foundation

extension MootAIChild {
    public func backend(descriptor: ModelPackageDescriptor, judgeTemplateSHA256: String?) async throws -> MootAIBackend {
        try await modelChild(creating: descriptor.packageID)
            .backend(descriptor: descriptor, judgeTemplateSHA256: judgeTemplateSHA256)
    }

    public func exchange(model: String?, startUnit: ModelComputeUnit? = nil, packageID: String? = nil,
                         timeoutSeconds: TimeInterval, answersWork: Bool,
                         _ build: @Sendable (UInt64) -> MootAIProtocol.Request) async throws
        -> MootAIProtocol.Response {
        let request = build(0)
        let child = try await route(model: model, startUnit: startUnit, packageID: packageID ?? request.packageID,
                                    part: MootAIHostingPart(serving: request))
        return try await child.exchange(model: model, packageID: packageID, timeoutSeconds: timeoutSeconds,
                                        answersWork: answersWork, build)
    }

    func route(model: String?, startUnit: ModelComputeUnit?, packageID: String?, part: MootAIHostingPart?)
        async throws -> MootAIModelChild {
        if let packageID { return modelChild(creating: packageID) }
        guard let model else { return try await firstRunningChild() }
        let child = modelChild(creating: model, startUnit: startUnit)
        if let part {
            hostedParts[MootAIChildKey(model: model, startUnit: startUnit)] = part
            await child.host(part.of(hosting))
        }
        return child
    }

    func firstRunningChild() async throws -> MootAIModelChild {
        for child in modelChildrenInKeyOrder() {
            if await child.isRunning() { return child }
        }
        throw MootAIFailure.unavailable("no mootai child runs")
    }
}
#endif
