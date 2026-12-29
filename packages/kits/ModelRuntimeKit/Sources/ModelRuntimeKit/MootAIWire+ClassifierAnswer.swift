import Foundation

extension MootAIWire {
    static func classifierAnswer(_ request: Request, host: ModelHost) async -> Response {
        if let descriptor = request.classifierLoad?.descriptor, (try? descriptor.validateIdentity()) == nil {
            return await refusedLoadAnswer(
                MootAIProtocol.RefusedClassifierLoad(protocolVersion: request.protocolVersion, requestID: request.requestID,
                                                     packageID: descriptor.packageID, operationCount: request.operationCount),
                host: host)
        }
        let packageID = packageID(of: request)
        var backends: [String: any ModelRuntimeBackend] = [:]
        if request.classifierUnload == nil, let packageID, let loaded = await host.backend(packageID) {
            backends[packageID] = ModelHostRunBackend(host: host, packageID: packageID, backend: loaded)
        }
        var response = await CoreAIClassifierWorkerLoop.answer(request, backends: &backends) { descriptor, judge in
            do { return try await host.loadBackend(descriptor, judgeTemplateSHA256: judge) }
            catch { throw ModelHostError.runtimeFailure(forLoadError: error) }
        }
        guard let packageID else { return response }
        // The host unloads the package's backend and discards its load in flight.
        if request.classifierUnload != nil { await host.unloadBackend(packageID) }
        if request.classifierLoad != nil, response.error != nil {
            response.errorCode = await code(for: packageID, host: host)
        } else if request.classify != nil || request.generate != nil,
                  response.runtimeFailure == MootAIProtocol.runtimeFailureName(.resourceDenied) {
            response.errorCode = await code(for: packageID, host: host)
        }
        return response
    }
}
