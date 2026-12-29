import Foundation

extension JSONRPCRequest {
    public func encoded() throws -> Data {
        var out = Data(#"{"jsonrpc":"2.0""#.utf8)
        if let id {
            out.append(Data(#","id":"#.utf8))
            out.append(try id.encoded())
        }
        out.append(Data(#","method":"#.utf8))
        out.append(try JSONValue.string(method).encoded())
        if let params {
            out.append(Data(#","params":"#.utf8))
            out.append(try params.encoded())
        }
        out.append(Data("}".utf8))
        return out
    }
}
