import Foundation

extension JSONRPCResponse {
    public func encoded() throws -> Data {
        var out = Data(#"{"jsonrpc":"#.utf8)
        out.append(try JSONValue.string(jsonrpc).encoded())
        out.append(Data(#","id":"#.utf8))
        out.append(try id.encoded())
        switch payload {
        case .result(let value):
            out.append(Data(#","result":"#.utf8))
            out.append(try value.encoded())
        case .error(let error):
            out.append(Data(#","error":"#.utf8))
            out.append(try error.encoded())
        }
        out.append(Data("}".utf8))
        return out
    }
}
