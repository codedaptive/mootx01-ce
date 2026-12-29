import AriaMCPWire
import ServingLib
import Foundation

/// Ask the resident daemon to open the manager setup window and decode its answer.
public enum ManagerSetupWindowClient {
    /// The first-party method that opens the manager setup window
    /// (ARIA_MCP_INTERFACE § 13.4), as AriaMcpKit's wire module declares it.
    public static let method = ServingProfile.mootx01.openManagerSetupWindowMethod

    /// Map a response to an outcome by its result shape or error code only;
    /// the error message is never read.
    public static func decode(_ response: JSONRPCResponse) -> ManagerSetupWindowOutcome {
        switch response.payload {
        case .result(let result):
            guard let code = result.objectValue?["setup_code"]?.stringValue, !code.isEmpty else {
                return .refused(.malformedResult)
            }
            return .opened(ManagerSetupWindowCode(code))
        case .error(let error) where error.code == JSONRPCErrorCode.internalError:
            return .daemonUnavailable(.internalError)
        case .error(let error):
            return .refused(.rpcError(code: error.code))
        }
    }

    /// Send one parameterless, id-bearing request through the caller's generic
    /// lane, or report no connection without sending when there is no caller.
    public static func open(from caller: (any MootEstateCalling)?) async -> ManagerSetupWindowOutcome {
        guard let caller else {
            return .daemonUnavailable(.noConnection)
        }
        let request = JSONRPCRequest(id: .string(UUID().uuidString), method: method, params: nil)
        guard let response = await caller.handle(request) else {
            return .daemonUnavailable(.unanswered)
        }
        return decode(response)
    }

    /// A short English diagnostic naming the outcome kind; never the setup code.
    public static func logLine(for outcome: ManagerSetupWindowOutcome) -> String {
        switch outcome {
        case .opened:
            return "Manager setup window opened"
        case .refused(.rpcError(let code)):
            return "Manager setup window refused: RPC error \(code)"
        case .refused(.malformedResult):
            return "Manager setup window refused: malformed result"
        case .daemonUnavailable(.noConnection):
            return "Manager setup window unavailable: no daemon connection"
        case .daemonUnavailable(.unanswered):
            return "Manager setup window unavailable: daemon did not answer"
        case .daemonUnavailable(.internalError):
            return "Manager setup window unavailable: daemon internal error"
        }
    }
}
