extension MootAIWire {
    public static func refusedLoadAnswer(_ refused: MootAIProtocol.RefusedClassifierLoad, host: ModelHost) async -> Response {
        if let failure = MootAIProtocol.envelopeFailure(requestID: refused.requestID, protocolVersion: refused.protocolVersion,
                                                        operationCount: refused.operationCount, serving: "mootai") {
            return failure
        }
        await host.refusedBackendLoad(refused.packageID)
        return Response.classifierFailure(requestID: refused.requestID, RuntimeFailure.unsupportedPackage)
    }
}
