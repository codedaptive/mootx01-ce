import Foundation

public enum JSONUTF8Gate {

    public static func requireUTF8(in data: Data) throws {
        if data.starts(with: [0xEF, 0xBB, 0xBF]) { throw JSONValueError.notUTF8 }
        try data.withUnsafeBytes { buffer in
            var bytes = buffer.makeIterator()
            var decoder = Unicode.UTF8()
            while true {
                switch decoder.decode(&bytes) {
                case .scalarValue(let scalar):
                    if scalar.value == 0 { throw JSONValueError.notUTF8 }
                case .error:
                    throw JSONValueError.notUTF8
                case .emptyInput:
                    return
                }
            }
        }
    }
}
