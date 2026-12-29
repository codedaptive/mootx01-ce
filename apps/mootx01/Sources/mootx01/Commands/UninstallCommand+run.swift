import ArgumentParser
import Foundation
import GeniusLocusKit
import MootInstallerCore

extension UninstallCommand {
    func run() async throws {
        let home = FileManager.default.homeDirectoryForCurrentUser
        let cwd = URL(fileURLWithPath: FileManager.default.currentDirectoryPath)
        let env = ProcessInfo.processInfo.environment

        if target == nil { try Self.stopIfEstateInsideTree() }
        let clients = try AgentPicker.pick(yes: yes, target: target, purpose: .uninstall, homeDirectory: home)
        let wiredCount = target == nil ? MCPClients.supported.filter { $0.wired(homeDirectory: home) }.count : 0
        if let line = Self.noClientsStop(wiredCount: wiredCount, chosenCount: clients.count, purge: purge, target: target) {
            print(line)
            return
        }

        if purge, target != nil {
            print("--purge requires a full uninstall (drop --target).")
            throw ExitCode.failure
        }

        print("\nUninstalling mootx01 from \(clients.count) client(s)...")

        try Self.teardown(
            homeDirectory: home,
            environment: env,
            restoresCodexMemory: Self.restoresCodexMemory(target: target, clientIDs: clients.map(\.id)),
            removesHarnessMemory: target == nil
        ) {
            try removeInstalledArtifacts(clients: clients, home: home, cwd: cwd)
        }

        print("\nDone. Restart your MCP client to apply changes.")
    }

    private func removeInstalledArtifacts(clients: [MCPClient], home: URL, cwd: URL) throws {
        for client in clients {
            do {
                let outcome = try Installer.uninstall(
                    client: client,
                    homeDirectory: home,
                    workingDirectory: cwd,
                    local: false
                )
                switch outcome {
                case .notPresent:
                    print("  ⓘ \(client.displayName): no entry present")
                case .removed:
                    print("  ✓ \(client.displayName)")
                case let .retainedForeign(reason, path):
                    print("  ⚠ \(client.displayName): a non-default mootx01 entry at \(path) (\(reason)) was left untouched — remove it by hand if intended")
                }
            } catch {
                print("  ✗ \(client.displayName): \(error)")
            }
        }

        if clients.contains(where: { $0.id == "claude-code" }) {
            let settingsURL = MootPaths.globalClaudeSettingsURL(homeDirectory: home)
            do {
                try PermissionsWriter.remove(from: settingsURL)
            } catch {
                print("  ✗ Could not remove permissions: \(error)")
            }
        }

        if target == nil {
            #if os(macOS)
            LaunchAgent.uninstall(homeDirectory: home)
            print("  ✓ Stopped and removed the management console (launchd).")
            LaunchAgent.uninstallDaemon(homeDirectory: home)
            print("  ✓ Stopped and removed the resident mootx01 daemon (launchd).")
            LaunchAgent.uninstallDaemonBundle(homeDirectory: home)
            print("  ✓ Stopped and removed the Community daemon provider (launchd).")
            #endif

            print(Self.removeInstallTree(EstateCatalog.installTree()))

            try removeUserData()
        }
    }
}
