import Foundation

/// Strict local framing used by confirmation transcripts and evidence.
enum SecretSyncRecoveryFrame {
  static func encode(_ fields: [SecretSyncRecoveryFrameField]) throws -> Data {
    guard fields.count <= Int(UInt16.max) else {
      throw SecretSyncRecoveryError.invalidConfirmation
    }
    var previous: UInt16?
    var result = uint16(UInt16(fields.count))
    for field in fields {
      if let previous, field.tag <= previous {
        throw SecretSyncRecoveryError.invalidConfirmation
      }
      guard field.value.count <= Int(UInt32.max) else {
        throw SecretSyncRecoveryError.invalidConfirmation
      }
      result.append(uint16(field.tag))
      result.append(uint32(UInt32(field.value.count)))
      result.append(field.value)
      previous = field.tag
    }
    return result
  }

  static func decode(_ data: Data) throws -> [SecretSyncRecoveryFrameField] {
    var cursor = 0
    guard let count = readUInt16(data, cursor: &cursor) else {
      throw SecretSyncRecoveryError.invalidConfirmation
    }
    var fields = [SecretSyncRecoveryFrameField]()
    fields.reserveCapacity(Int(count))
    var previous: UInt16?
    for _ in 0..<count {
      guard
        let tag = readUInt16(data, cursor: &cursor),
        let length = readUInt32(data, cursor: &cursor),
        Int(length) <= data.count - cursor,
        previous == nil || tag > previous!
      else {
        throw SecretSyncRecoveryError.invalidConfirmation
      }
      let end = cursor + Int(length)
      fields.append(
        SecretSyncRecoveryFrameField(
          tag: tag,
          value: Data(data[cursor..<end])
        )
      )
      cursor = end
      previous = tag
    }
    guard cursor == data.count else {
      throw SecretSyncRecoveryError.invalidConfirmation
    }
    return fields
  }

  static func constantTimeEqual32(_ lhs: Data, _ rhs: Data) -> Bool {
    guard lhs.count == 32, rhs.count == 32 else { return false }
    var difference: UInt8 = 0
    for index in 0..<32 {
      difference |= lhs[index] ^ rhs[index]
    }
    return difference == 0
  }

  static func uuid(_ value: UUID) -> Data {
    var bytes = value.uuid
    return withUnsafeBytes(of: &bytes) { Data($0) }
  }

  static func uuid(from data: Data) throws -> UUID {
    guard data.count == 16 else {
      throw SecretSyncRecoveryError.invalidConfirmation
    }
    let bytes = [UInt8](data)
    return UUID(uuid: (
      bytes[0], bytes[1], bytes[2], bytes[3],
      bytes[4], bytes[5], bytes[6], bytes[7],
      bytes[8], bytes[9], bytes[10], bytes[11],
      bytes[12], bytes[13], bytes[14], bytes[15]
    ))
  }

  static func uint16(_ value: UInt16) -> Data {
    var value = value.bigEndian
    return withUnsafeBytes(of: &value) { Data($0) }
  }

  static func uint32(_ value: UInt32) -> Data {
    var value = value.bigEndian
    return withUnsafeBytes(of: &value) { Data($0) }
  }

  static func uint64(_ value: UInt64) -> Data {
    var value = value.bigEndian
    return withUnsafeBytes(of: &value) { Data($0) }
  }

  private static func readUInt16(
    _ data: Data,
    cursor: inout Int
  ) -> UInt16? {
    guard data.count - cursor >= 2 else { return nil }
    let value = (UInt16(data[cursor]) << 8) | UInt16(data[cursor + 1])
    cursor += 2
    return value
  }

  private static func readUInt32(
    _ data: Data,
    cursor: inout Int
  ) -> UInt32? {
    guard data.count - cursor >= 4 else { return nil }
    var value: UInt32 = 0
    for byte in data[cursor..<(cursor + 4)] {
      value = (value << 8) | UInt32(byte)
    }
    cursor += 4
    return value
  }
}
