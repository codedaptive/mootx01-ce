import Foundation

public enum JSONRPCErrorCode {
    public static let parseError: Int = -32700
    public static let invalidRequest: Int = -32600
    public static let methodNotFound: Int = -32601
    public static let invalidParams: Int = -32602
    public static let internalError: Int = -32603
    public static let toolDispatchFailure: Int = -32010
}
