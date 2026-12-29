import Foundation
import Testing
import PersistenceKit
@testable import MootManager

/// An error that is not a `StorageError`, whose `String(describing:)` is its text.
private struct OtherError: Error, CustomStringConvertible {
    let description: String
}

@Suite struct EstateKeyCustodyStartErrorTests {
    @Test(arguments: [
        (StorageError.backendError(underlying: "x") as any Error & Sendable,
         StorageError.backendError(underlying: "the estate key for /tmp/A B cannot be used: x")),
        (StorageError.backendUnavailable(reason: "y"),
         StorageError.backendUnavailable(reason: "the estate key for /tmp/A B cannot be used: y")),
        (OtherError(description: "z"),
         StorageError.backendError(underlying: "the estate key for /tmp/A B cannot be used: z")),
    ])
    func startErrorNamesTheDirectoryAndKeepsTheCase(error: any Error & Sendable, expected: StorageError) {
        let directory = URL(fileURLWithPath: "/tmp/A B", isDirectory: true)
        #expect(EstateKeyCustody.startError(error, directory: directory) == expected)
    }
}
