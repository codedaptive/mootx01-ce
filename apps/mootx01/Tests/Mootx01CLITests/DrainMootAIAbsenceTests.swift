#if os(macOS)
import Foundation
import Testing
@testable import mootx01

@Suite("Drain mootai absence")
struct DrainMootAIAbsenceTests {
    enum Bin: Sendable {
        case unresolved, noMootAI, mootaiNotExecutable, mootaiExecutable, mootaiDirectory, mootaiSymlinkToExecutable,
             mootaiGroupExecOnly
    }

    // Expected values follow the Rust ModelRuntimeKit predicate (`is_executable_file.rs`): a regular file (symlinks
    // followed) with any exec bit set.
    @Test(arguments: [
        (Bin.unresolved, false),
        (Bin.noMootAI, false),
        (Bin.mootaiNotExecutable, false),
        (Bin.mootaiExecutable, true),
        (Bin.mootaiDirectory, false),
        (Bin.mootaiSymlinkToExecutable, true),
        (Bin.mootaiGroupExecOnly, true),
    ] as [(Bin, Bool)])
    func mootaiPresentOnlyForAnExecutableMootAI(bin: Bin, expected: Bool) throws {
        let fm = FileManager.default
        let root = fm.temporaryDirectory.appendingPathComponent("drain-mootai-\(UUID().uuidString)")
        let dir = root.appendingPathComponent("bin")
        try fm.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? fm.removeItem(at: root) }
        let mootai = dir.appendingPathComponent("mootai")
        switch bin {
        case .unresolved, .noMootAI: break
        case .mootaiNotExecutable:
            try #require(fm.createFile(atPath: mootai.path, contents: Data(), attributes: [.posixPermissions: 0o644]))
        case .mootaiExecutable:
            try #require(fm.createFile(atPath: mootai.path, contents: Data(), attributes: [.posixPermissions: 0o755]))
        case .mootaiDirectory:
            try fm.createDirectory(at: mootai, withIntermediateDirectories: false,
                                   attributes: [.posixPermissions: 0o755])
        case .mootaiSymlinkToExecutable:
            let target = root.appendingPathComponent("real-mootai")
            try #require(fm.createFile(atPath: target.path, contents: Data(), attributes: [.posixPermissions: 0o755]))
            try fm.createSymbolicLink(at: mootai, withDestinationURL: target)
        case .mootaiGroupExecOnly:
            try #require(fm.createFile(atPath: mootai.path, contents: Data(), attributes: [.posixPermissions: 0o610]))
        }
        let executable: URL? = bin == .unresolved ? nil : dir.appendingPathComponent("mootx01")
        #expect(DrainMootAIAbsence.mootaiPresent(executableURL: executable) == expected)
    }

    @Test(arguments: [
        (true, true, "mootx01 drain: no mootai beside the current executable; recall compression stays off, and the lattice-score and fact-extraction lanes stay owed"),
        (true, false, "mootx01 drain: no mootai beside the current executable; recall compression stays off, and the lattice-score lane stays owed"),
        (false, true, "mootx01 drain: could not resolve the current executable; recall compression stays off, and the lattice-score and fact-extraction lanes stay owed"),
        (false, false, "mootx01 drain: could not resolve the current executable; recall compression stays off, and the lattice-score lane stays owed"),
    ] as [(Bool, Bool, String)])
    func lineNamesWhatStaysOffAndOwed(hasExecutable: Bool, factLaneOwed: Bool, expected: String) {
        let executable: URL? = hasExecutable ? URL(fileURLWithPath: "/opt/mootx01/bin/mootx01") : nil
        #expect(DrainMootAIAbsence.line(executableURL: executable, factLaneOwed: factLaneOwed) == expected)
    }
}
#endif
