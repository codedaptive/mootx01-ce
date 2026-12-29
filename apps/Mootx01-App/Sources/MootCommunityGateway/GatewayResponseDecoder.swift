import AriaMCPWire
import ServingLib
import Foundation

package enum GatewayResponseDecoder {
    package static func rendered(
        request: JSONRPCRequest,
        response: JSONRPCResponse
    ) -> GatewayCall {
        let (text, structured, isError) = GatewayResultFlattener.flatten(response)
        return GatewayCall(
            requestJSON: GatewayJSONText.pretty(request.asRequestJSONValue),
            responseJSON: GatewayJSONText.pretty(response),
            text: text,
            structured: structured,
            isError: isError,
            failureDisposition: isError ? .server : .none
        )
    }

    package static func unanswered(
        request: JSONRPCRequest,
        note: String
    ) -> GatewayCall {
        GatewayCall(
            requestJSON: GatewayJSONText.pretty(request.asRequestJSONValue),
            responseJSON: "(\(note))",
            text: "",
            structured: nil,
            isError: true,
            failureDisposition: .transport
        )
    }

    package static func transportFailure(
        request: JSONRPCRequest,
        error: any Error
    ) -> GatewayCall {
        let reason = String(describing: error)
        return GatewayCall(
            requestJSON: GatewayJSONText.pretty(request.asRequestJSONValue),
            responseJSON: "(transport failure: \(reason))",
            text: reason,
            structured: nil,
            isError: true,
            failureDisposition: .transport
        )
    }
}
