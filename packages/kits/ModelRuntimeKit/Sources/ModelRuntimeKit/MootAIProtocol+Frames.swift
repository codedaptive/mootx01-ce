import Foundation

extension MootAIProtocol {
    /// Write `value` to `handle` as one frame: its JSON's 4-byte big-endian
    /// length, then the JSON.
    ///
    /// - Throws: `ProtocolError.invalidFrameLength` for an empty or oversized
    ///   envelope; the encoder's or the handle's error.
    public static func write<T: Encodable>(_ value: T, to handle: FileHandle) throws {
        let payload = try JSONEncoder().encode(value)
        guard !payload.isEmpty, payload.count <= maximumFrameBytes else {
            throw ProtocolError.invalidFrameLength(payload.count)
        }
        let length = UInt32(payload.count)
        let header = Data([
            UInt8((length >> 24) & 0xff), UInt8((length >> 16) & 0xff),
            UInt8((length >> 8) & 0xff), UInt8(length & 0xff),
        ])
        try handle.write(contentsOf: header)
        try handle.write(contentsOf: payload)
    }

    /// Read one frame from `handle` and decode it as `type`. With
    /// `allowCleanEOF`, a pipe that ends before a frame starts gives nil.
    ///
    /// - Throws: `ProtocolError` for a bad length, a pipe ending inside a
    ///   frame, or an envelope that does not decode.
    public static func read<T: Decodable>(
        _ type: T.Type,
        from handle: FileHandle,
        allowCleanEOF: Bool = false
    ) throws -> T? {
        guard let payload = try readFrame(from: handle, allowCleanEOF: allowCleanEOF) else { return nil }
        do {
            return try JSONDecoder().decode(type, from: payload)
        } catch {
            throw ProtocolError.decode(String(describing: error))
        }
    }

    static func readFrame(from handle: FileHandle, allowCleanEOF: Bool) throws -> Data? {
        guard let header = try readExactly(
            4, from: handle, allowCleanEOF: allowCleanEOF) else { return nil }
        let bytes = [UInt8](header)
        let length = Int(
            (UInt32(bytes[0]) << 24) | (UInt32(bytes[1]) << 16)
                | (UInt32(bytes[2]) << 8) | UInt32(bytes[3]))
        guard length > 0, length <= maximumFrameBytes else {
            throw ProtocolError.invalidFrameLength(length)
        }
        guard let payload = try readExactly(
            length, from: handle, allowCleanEOF: false) else {
            throw ProtocolError.unexpectedEOF
        }
        do {
            return try DescriptorWholeNumberPrepass.canonicalize(
                payload, descriptorAt: ["classifierLoad", "descriptor"])
        } catch {
            throw ProtocolError.decode(String(describing: error))
        }
    }

    private static func readExactly(
        _ count: Int,
        from handle: FileHandle,
        allowCleanEOF: Bool
    ) throws -> Data? {
        var data = Data()
        while data.count < count {
            // Each read inside its own autorelease pool: FileHandle hands the bytes back as an autoreleased object,
            // and this loop runs for every worker frame of a drain with no pool draining them otherwise.
            let ended = try autoreleasepool { () throws -> Bool in
                let chunk = try handle.read(upToCount: count - data.count) ?? Data()
                if chunk.isEmpty { return true }
                data.append(chunk)
                return false
            }
            if ended {
                if allowCleanEOF, data.isEmpty { return nil }
                throw ProtocolError.unexpectedEOF
            }
        }
        return data
    }
}
