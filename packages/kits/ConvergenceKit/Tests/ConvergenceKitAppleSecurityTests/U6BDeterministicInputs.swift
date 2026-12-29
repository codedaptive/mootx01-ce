import Foundation

final class U6BDeterministicInputs: @unchecked Sendable {
  private let lock = NSLock()
  private var entropyCounter: UInt8
  private var uuidCounter: UInt64

  init(offset: Int) {
    entropyCounter = UInt8(offset & 0xff)
    uuidCounter = UInt64(offset + 1)
  }

  func entropy() throws -> Data {
    lock.lock()
    defer { lock.unlock() }
    let start = entropyCounter
    entropyCounter &+= 1
    return Data((0..<32).map { start &+ UInt8($0) })
  }

  func uuid() -> UUID {
    lock.lock()
    defer { lock.unlock() }
    var bytes = [UInt8](repeating: 0, count: 16)
    var counter = uuidCounter.bigEndian
    withUnsafeBytes(of: &counter) {
      bytes.replaceSubrange(8..<16, with: $0)
    }
    uuidCounter += 1
    return UUID(uuid: (
      bytes[0], bytes[1], bytes[2], bytes[3],
      bytes[4], bytes[5], bytes[6], bytes[7],
      bytes[8], bytes[9], bytes[10], bytes[11],
      bytes[12], bytes[13], bytes[14], bytes[15]
    ))
  }
}
