import Foundation
import Testing
@testable import MootDaemonProvider

// Proof that the scratch owner used throughout this target removes its
// directory on the throw path, not only on normal return. The probe body
// creates a ScratchDirectory, writes into it, then throws out of the scope
// that owns it. The directory must be gone once the error has propagated.

private struct ScratchProbeFailure: Error {}

@Test func scratchDirectoryIsRemovedWhenOwningBodyThrows() {
    var recorded: URL?
    func body() throws {
        let scratch = ScratchDirectory()
        recorded = scratch.url
        try Data("probe".utf8).write(to: scratch.url.appendingPathComponent("probe.bin"))
        throw ScratchProbeFailure()
    }
    #expect(throws: ScratchProbeFailure.self) { try body() }
    guard let url = recorded else {
        Issue.record("the probe body never reached the scratch allocation")
        return
    }
    #expect(!FileManager.default.fileExists(atPath: url.path),
        "the scratch directory must not survive the throw that unwound its owner")
}
