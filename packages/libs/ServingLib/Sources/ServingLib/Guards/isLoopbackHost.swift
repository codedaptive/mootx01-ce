public func isLoopbackHost(_ host: String?) -> Bool {
    guard let host else { return true }
    var value = Array(host.utf8)[...]
    while let first = value.first, first == 0x20 || first == 0x09 {
        value.removeFirst()
    }
    while let last = value.last, last == 0x20 || last == 0x09 {
        value.removeLast()
    }
    if value.isEmpty { return true }
    for name in ["127.0.0.1", "localhost", "[::1]"] {
        let nameBytes = Array(name.utf8)
        guard value.count >= nameBytes.count else { continue }
        let headMatches = zip(value.prefix(nameBytes.count), nameBytes).allSatisfy { pair in
            hostByteASCIILowercased(pair.0) == pair.1
        }
        guard headMatches else { continue }
        let rest = value.dropFirst(nameBytes.count)
        if rest.isEmpty { return true }
        guard rest.first == 0x3A else { return false }
        return isLoopbackPort(rest.dropFirst())
    }
    return false
}

private func hostByteASCIILowercased(_ byte: UInt8) -> UInt8 {
    (0x41...0x5A).contains(byte) ? byte | 0x20 : byte
}

private func isLoopbackPort(_ port: ArraySlice<UInt8>) -> Bool {
    guard (1...5).contains(port.count) else { return false }
    var value = 0
    for byte in port {
        guard (0x30...0x39).contains(byte) else { return false }
        value = value * 10 + Int(byte - 0x30)
    }
    return (1...65535).contains(value)
}
