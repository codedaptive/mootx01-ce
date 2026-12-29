#if os(macOS)
import Foundation
import Testing
import ModelRuntimeKit

/// Rust twin: mootai_child::tests::is_executable_file_tests::init_accepts_only_an_executable_regular_file
@Suite struct MootAIChildExecutableFileTests {
    enum Case: String, CaseIterable {
        case directory0755, regularFile0644, regularFile0755, symlinkToRegularFile0755
    }

    @Test(arguments: Case.allCases)
    func initAcceptsOnlyAnExecutableRegularFile(testCase: Case) throws {
        let manager = FileManager.default
        let directory = manager.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try manager.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? manager.removeItem(at: directory) }
        let file = directory.appendingPathComponent("executable")

        if testCase == .directory0755 {
            try manager.createDirectory(at: file, withIntermediateDirectories: false)
        } else {
            try Data().write(to: file)
        }
        try manager.setAttributes([.posixPermissions: testCase == .regularFile0644 ? 0o644 : 0o755],
                                  ofItemAtPath: file.path)
        let executable: URL
        if testCase == .symlinkToRegularFile0755 {
            executable = directory.appendingPathComponent("link")
            try manager.createSymbolicLink(at: executable, withDestinationURL: file)
        } else {
            executable = file
        }

        if testCase == .directory0755 || testCase == .regularFile0644 {
            #expect(throws: MootAIFailure.unavailable("mootai executable is unavailable")) {
                try MootAIChild(executableURL: executable)
            }
        } else {
            let child = try MootAIChild(executableURL: executable)
            #expect(child.executableURL == executable)
        }
    }
}
#endif
