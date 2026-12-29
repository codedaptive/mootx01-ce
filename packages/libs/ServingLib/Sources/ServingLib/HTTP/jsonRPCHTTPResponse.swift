import Foundation
import LoopbackHTTP

public func jsonRPCHTTPResponse(_ response: JSONRPCResponse, logger: any ServingLogger) -> HTTPResponse {
    do {
        return .json(status: 200, body: try response.encoded())
    } catch {
        logger.log("HTTP response encode failed: \(error)")
        return jsonRPCErrorHTTPResponse(.null, code: JSONRPCErrorCode.internalError, message: "Internal error: \(error)")
    }
}
