import Foundation

extension JSONRPCError {
    func encoded() throws -> Data {
        var out = Data(#"{"code":"#.utf8)
        out.append(try JSONValue.integer(Int64(code)).encoded())
        out.append(Data(#","message":"#.utf8))
        out.append(try JSONValue.string(message).encoded())
        if let data {
            out.append(Data(#","data":"#.utf8))
            out.append(try data.encoded())
        }
        out.append(Data("}".utf8))
        return out
    }
}
