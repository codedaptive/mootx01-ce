func redactionEscapeAt(_ bytes: [UInt8], _ index: Int) -> UInt8? {
    func digit(_ byte: UInt8) -> UInt8? {
        switch byte {
        case 48...57: byte - 48
        case 65...70: byte - 65 + 10
        case 97...102: byte - 97 + 10
        default: nil
        }
    }

    guard bytes[index] == 37, bytes.count - index >= 3,
          let high = digit(bytes[index + 1]), let low = digit(bytes[index + 2]) else { return nil }
    return high << 4 | low
}
