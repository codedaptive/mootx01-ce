import Foundation

extension MootAIProtocol.RefusedClassifierLoad {
    init(payload: Data) throws {
        guard let wire = try JSONDecoder().decode(MootAIProtocol.FrameHeader.self, from: payload)
            .classifierLoad?.descriptor else {
            throw RuntimeFailure.unsupportedPackage
        }
        let decoder = JSONDecoder()
        decoder.userInfo[.skipsIdentityRefusal] = true
        let request = try decoder.decode(MootAIProtocol.Request.self, from: payload)
        self.init(protocolVersion: request.protocolVersion, requestID: request.requestID,
                  packageID: wire.packageID, operationCount: request.operationCount)
    }
}
