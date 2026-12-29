package func isEstateIDSchemaName(_ name: String) -> Bool {
    let bytes = Array(name.utf8)
    let prefix = Array("pk_".utf8)
    guard bytes.starts(with: prefix) else { return false }
    let body = bytes.dropFirst(prefix.count)
    switch body.count {
    case 32:
        return body.allSatisfy(isASCIIHexByte)
    case 36:
        return body.enumerated().allSatisfy { offset, byte in
            switch offset {
            case 8, 13, 18, 23: return byte == 0x2D
            default: return isASCIIHexByte(byte)
            }
        }
    default:
        return false
    }
}

private func isASCIIHexByte(_ byte: UInt8) -> Bool {
    (0x30...0x39).contains(byte) || (0x41...0x46).contains(byte) || (0x61...0x66).contains(byte)
}
