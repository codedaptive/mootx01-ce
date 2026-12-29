// Proves `mootx01 dream` and `serve` launch the lattice scorer's mootai from beside the executable the kernel
// started, never from argv[0] (absolute path to a decoy, or a bare name beside a decoy working directory). Fact
// extraction is Off, so the lattice scorer is the mootai launch both commands reach. Rust twin:
// rust/tests/integration/mootai_argv_zero.rs.
#if os(macOS) && canImport(CoreAI)
import Darwin
import Foundation
import Testing
@testable import GeniusLocusKit
@testable import Mootx01TestSupport

@Suite("mootai executable identity")
struct MootAIArgvZeroTests {
    @Test(arguments: ["dream", "serve"], ["absolute", "bare"])
    func mootAINeverTrustsArgvZero(_ command: String, _ spelling: String) async throws {
        let fm = FileManager.default
        let layout = try DreamRefusalFixture.layout()
        defer { try? fm.removeItem(at: layout.root) }
        let root = layout.root.resolvingSymlinksInPath()
        let real = root.appendingPathComponent("real")
        let decoy = root.appendingPathComponent("decoy")
        let home = root.appendingPathComponent("home")
        for directory in [real, decoy, home] {
            try fm.createDirectory(at: directory, withIntermediateDirectories: true)
        }
        let executable = real.appendingPathComponent("mootx01")
        let product = try productBinary()
        try fm.copyItem(at: product, to: executable)
        for resource in try fm.contentsOfDirectory(at: product.deletingLastPathComponent(),
                                                   includingPropertiesForKeys: nil) where resource.pathExtension == "bundle" {
            try fm.copyItem(at: resource, to: real.appendingPathComponent(resource.lastPathComponent))
        }
        try Data().write(to: decoy.appendingPathComponent("mootx01"))
        let launched = root.appendingPathComponent("launched")
        for (directory, marker) in [(real, "real"), (decoy, "decoy")] {
            let child = directory.appendingPathComponent("mootai")
            try "#!/bin/sh\necho \(marker) >> \"\(launched.path)\"\nexit 1\n"
                .write(to: child, atomically: true, encoding: .utf8)
            try fm.setAttributes([.posixPermissions: 0o755], ofItemAtPath: child.path)
        }
        // The fixture's config.json enables fdc_scoring with absolute classifier paths, and its estate holds one
        // capture the lattice scorer owes a score: dream's lattice batch and serve's lattice worker both reach mootai.
        try await DreamRefusalFixture.withEstate(root: root) { kit, handle in
            try await kit.provisionPreference(.factExtraction, .off, for: handle, now: DreamRefusalFixture.now)
        }

        let argv0 = spelling == "absolute" ? decoy.appendingPathComponent("mootx01").path : "mootx01"
        let args = [argv0, command, "--db", root.path] + (command == "serve" ? ["--http", "0"] : [])
        let environment = ["HOME=\(home.path)", "CFFIXED_USER_HOME=\(home.path)",
                           "XDG_CONFIG_HOME=\(home.path)/config", "XDG_DATA_HOME=\(home.path)/data",
                           "XDG_CACHE_HOME=\(home.path)/cache", "TMPDIR=\(home.path)", "PATH=/usr/bin:/bin",
                           "MOOTX01_BRAIN_TICK_MS=100"]
        let argv = args.map { strdup($0) } + [nil]
        let envp = environment.map { strdup($0) } + [nil]
        defer { for pointer in argv + envp { free(pointer) } }
        var actions: posix_spawn_file_actions_t?
        try #require(posix_spawn_file_actions_init(&actions) == 0)
        defer { posix_spawn_file_actions_destroy(&actions) }
        try #require(posix_spawn_file_actions_addchdir_np(&actions, decoy.path) == 0)
        let log = root.appendingPathComponent("stderr")
        try #require(posix_spawn_file_actions_addopen(&actions, STDERR_FILENO, log.path, O_WRONLY | O_CREAT | O_TRUNC, 0o600) == 0)
        var pid: pid_t = 0
        let spawnResult = argv.withUnsafeBufferPointer { args in
            envp.withUnsafeBufferPointer { env in
                posix_spawn(&pid, executable.path, &actions, nil, args.baseAddress, env.baseAddress)
            }
        }
        try #require(spawnResult == 0)
        if command == "serve" {
            let deadline = Date().addingTimeInterval(30)
            while ((try? String(contentsOf: launched, encoding: .utf8)) ?? "").isEmpty && Date() < deadline {
                try? await Task.sleep(for: .milliseconds(100))
            }
            kill(pid, SIGKILL)
        }
        var status: Int32 = 0
        try #require(waitpid(pid, &status, 0) == pid)
        let markers = (try? String(contentsOf: launched, encoding: .utf8)) ?? ""
        let diagnostics = (try? String(contentsOf: log, encoding: .utf8)) ?? ""
        #expect(markers.split(separator: "\n").contains("real"), "\(command)/\(spelling) stderr: \(diagnostics)")
        #expect(!markers.split(separator: "\n").contains("decoy"), "\(command)/\(spelling) stderr: \(diagnostics)")
    }
}
#endif
