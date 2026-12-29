import Foundation
@testable import mootx01
@testable import MootInstallerCore

extension OutputRecording {
    static func capture<T>(_ body: () async throws -> T) async -> (result: Result<T, any Error>, stdout: String) {
        let recording = OutputRecording()
        let writer = recording.writer
        let result: Result<T, any Error>
        do {
            result = .success(try await Mootx01Output.$writer.withValue(writer) {
                try await ResidentDaemonQuiesce.$emit.withValue({ writer.standardOutput($0 + "\n") }, operation: body)
            })
        } catch {
            result = .failure(error)
        }
        return (result, recording.stdout.joined())
    }
}
