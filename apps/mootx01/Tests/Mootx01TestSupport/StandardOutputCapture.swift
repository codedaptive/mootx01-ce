import Foundation

public enum StandardOutputCapture {
    private actor Gate {
        private var occupied = false
        private var waiting: [CheckedContinuation<Void, Never>] = []

        func acquire() async {
            if occupied {
                await withCheckedContinuation { waiting.append($0) }
            } else {
                occupied = true
            }
        }

        func release() {
            if waiting.isEmpty {
                occupied = false
            } else {
                waiting.removeFirst().resume()
            }
        }
    }

    private static let gate = Gate()

    public static func capture<T>(_ body: () async throws -> T) async throws
        -> (result: Result<T, any Error>, stdout: String) {
        await gate.acquire()
        do {
            let output = try await redirected(body)
            await gate.release()
            return output
        } catch {
            await gate.release()
            throw error
        }
    }

    private static func redirected<T>(_ body: () async throws -> T) async throws
        -> (Result<T, any Error>, String) {
        guard let sink = tmpfile() else { throw CocoaError(.fileWriteUnknown) }
        defer { fclose(sink) }
        fflush(nil)
        let saved = dup(STDOUT_FILENO)
        guard saved >= 0 else { throw CocoaError(.fileWriteUnknown) }
        defer { close(saved) }
        guard dup2(fileno(sink), STDOUT_FILENO) >= 0 else { throw CocoaError(.fileWriteUnknown) }
        let result: Result<T, any Error>
        do {
            result = .success(try await body())
        } catch {
            result = .failure(error)
        }
        fflush(nil)
        while dup2(saved, STDOUT_FILENO) < 0 {
            if errno != EINTR { throw CocoaError(.fileWriteUnknown) }
        }
        let reader = FileHandle(fileDescriptor: fileno(sink), closeOnDealloc: false)
        try reader.seek(toOffset: 0)
        let data = try reader.readToEnd() ?? Data()
        guard let text = String(data: data, encoding: .utf8) else { throw CocoaError(.fileReadInapplicableStringEncoding) }
        return (result, text)
    }
}
