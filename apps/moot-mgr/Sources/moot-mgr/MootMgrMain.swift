// MootMgrMain.swift
//
// Entry point for the moot-mgr observer/manager process.
//
// The thin executable: resolve config from the environment, parse the
// subcommand, open the manager's store, run the command, print the result,
// and exit. The long-running `serve` command instead hands off to ResidentHost,
// which serves the HTTP read-plane and the control channel.
//
// stdout carries command output and `help` (exit 0). An unrecognised command
// prints usage to stderr and exits 2; any other failure prints one fatal line to
// stderr and exits 1, so the surface is script-friendly. The fatal line is
// "moot-mgr: <context>: <detail>", the context one of "cannot open store",
// "command failed" or "cannot start resident host", and the detail the error's
// description with every path the config knows replaced by "[private-path]"
// (`FatalLine`).

import Foundation
import MootManager

@main
struct MootMgrMain {

    static func main() async {
        // Drop argv[0]; parse the remainder into a typed command.
        let arguments = Array(CommandLine.arguments.dropFirst())

        guard let command = ManagerCLI.parse(arguments) else {
            // Unrecognised command: usage to stderr, nonzero exit.
            fputs(ManagerCLI.usage + "\n", stderr)
            exit(2)
        }

        // `help` needs no store — print and exit cleanly before opening anything.
        if command == .help {
            print(ManagerCLI.usage)
            return
        }

        // `serve` is the long-running resident-host surface: own the store,
        // serve the loopback HTTP read-API + gated UDS control channel, run the
        // retention loop, and block until the process is terminated (BUG-5). Handled here
        // (not via ManagerCLI.run, which covers only one-shot store operations).
        if command == .serve {
            await runResidentHost()
            return
        }

        // Resolve configuration (store path + retention window) from the env.
        let config = ManagerConfig.fromEnvironment()
        // The paths to redact are collected before the store is touched, as the
        // Rust entry point does, so what the start or the command does on disk
        // cannot change which paths a fatal line hides.
        let privatePaths = config.privatePaths
        let manager = MootManager(config: config)

        do {
            try await manager.start()
        } catch {
            fail(context: "cannot open store", error: error, paths: privatePaths)
            await manager.stop()
            exit(1)
        }
        do {
            // The CLI is a one-shot invocation, so reading the clock here is
            // the app's own boundary (determinism applies to engines/libs, not
            // the app's own loop — the computed cutoff is passed into the store).
            let output = try await ManagerCLI.run(command, manager: manager, now: Date())
            await manager.stop()
            print(output)
        } catch {
            fail(context: "command failed", error: error, paths: privatePaths)
            await manager.stop()
            exit(1)
        }
    }

    /// Print the fatal line for `error` to stderr, with `paths` redacted
    /// (`FatalLine`).
    static func fail(context: String, error: Error, paths: [String]) {
        let line = FatalLine.line(context: context, detail: String(describing: error), paths: paths)
        fputs(line + "\n", stderr)
    }

    /// Launch the resident host from the environment and block until the process
    /// is terminated. The retention loop and both network surfaces run inside
    /// the host; this entry point just keeps the process alive.
    static func runResidentHost() async {
        let config = ResidentHostConfig.fromEnvironment()
        // Collected before the start, as in `main`: the symlink-resolved forms
        // are read from disk, and the start creates directories.
        let privatePaths = config.privatePaths
        let host = ResidentHost(config: config)
        do {
            try await host.start()
        } catch {
            fail(context: "cannot start resident host", error: error, paths: privatePaths)
            exit(1)
        }
        let port = await host.boundHTTPPort()
        print("moot-mgr resident host running — HTTP 127.0.0.1:\(port), control UDS \(config.controlSocketPath)")
        // Block forever: the host's accept threads and retention loop do the
        // work. No SIGTERM/SIGINT handler calls host.stop(); the process is
        // stopped externally.
        while true {
            try? await Task.sleep(nanoseconds: 60 * 1_000_000_000)
        }
    }
}
