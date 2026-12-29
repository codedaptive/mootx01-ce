import Darwin
import Foundation

extension BridgeServer {
    static func nextLine(from handle: FileHandle, buffer: inout Data) async throws -> ClientLine? {
        var scannedCount = 0
        while true {
            if let nl = buffer.dropFirst(scannedCount).firstIndex(of: 0x0A) {
                let length = buffer.distance(from: buffer.startIndex, to: nl)
                if length > clientFrameMaxBytes {
                    buffer.removeSubrange(buffer.startIndex...nl)
                    return .overCap
                }
                let line = strippingTrailingCRs(buffer[buffer.startIndex..<nl])
                buffer.removeSubrange(buffer.startIndex...nl)
                scannedCount = 0
                if line.isEmpty { continue }
                return .line(line)
            }
            if buffer.count > clientFrameMaxBytes {
                // No over-cap remainder is accumulated: release the prefix and scan one
                // chunk at a time. Keep only bytes after LF for the next client frame.
                buffer.removeAll()
                while true {
                    let chunk = await readChunk(from: handle)
                    if chunk.isEmpty { return .overCap }
                    if let nl = chunk.firstIndex(of: 0x0A) {
                        buffer.append(contentsOf: chunk[chunk.index(after: nl)...])
                        return .overCap
                    }
                }
            }
            scannedCount = buffer.count
            let chunk = await readChunk(from: handle)
            if chunk.isEmpty {
                let rest = strippingTrailingCRs(buffer)
                buffer.removeAll()
                return rest.isEmpty ? nil : .line(rest)
            }
            buffer.append(chunk)
        }
    }

    private static func strippingTrailingCRs(_ bytes: Data) -> Data {
        guard let last = bytes.lastIndex(where: { $0 != 0x0D }) else { return Data() }
        return Data(bytes[...last])
    }

    /// Reads at most 64 KiB without blocking the executor. A single POSIX read returns
    /// whatever is ready on a pipe, while also bounding allocations for regular-file stdin.
    private static func readChunk(from handle: FileHandle) async -> Data {
        let descriptor = handle.fileDescriptor
        return await withCheckedContinuation { continuation in
            Thread.detachNewThread {
                var bytes = [UInt8](repeating: 0, count: 64 * 1_024)
                while true {
                    let count = bytes.withUnsafeMutableBytes {
                        Darwin.read(descriptor, $0.baseAddress, $0.count)
                    }
                    if count < 0, errno == EINTR { continue }
                    // A non-interrupt read error ends this client stream, just like EOF.
                    // The non-throwing chunk boundary cannot recover a failed descriptor;
                    // returning empty Data ends the session without an ObjC exception.
                    continuation.resume(returning: count > 0 ? Data(bytes.prefix(count)) : Data())
                    return
                }
            }
        }
    }
}
