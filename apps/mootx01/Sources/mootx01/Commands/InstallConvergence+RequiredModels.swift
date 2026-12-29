import AriaMCP
import Foundation
import MootInstallerCore
import MootProductIdentity

extension InstallConvergence {
    static func installRequiredModels(modelsDirectory: URL, payloadDirectories: [URL], settingsDirectory: URL,
                                      compile: ModelPackageInstaller.CompilePackage? = nil) async -> Bool {
        let packages: [RequiredModels.Package]
        do { packages = try RequiredModels.packages() } catch {
            print("  ✗ required models: the list is refused: \((error as? ModelInstallError)?.reason ?? "\(error)")")
            return false
        }
        return await installRequiredModels(
            installer: RequiredModels(modelsDirectory: modelsDirectory, payloadDirectories: payloadDirectories,
                                      repo: RequiredModels.repository(), github: SystemGitHubAccess(),
                                      fetch: ModelPackageInstaller.systemFetch),
            packages: packages, settingsDirectory: settingsDirectory, compile: compile)
    }

    static func installRequiredModels(installer: RequiredModels, packages: [RequiredModels.Package],
                                      settingsDirectory: URL,
                                      compile: ModelPackageInstaller.CompilePackage? = nil) async -> Bool {
        print("Required models (\(installer.modelsDirectory.path)):")
        let outcomes = await installer.ensureAll(packages)
        for outcome in outcomes {
            print("  \(await RequiredModels.line(after: outcome, modelsDirectory: installer.modelsDirectory, compile: compile))")
        }
        for (package, outcome) in zip(packages, outcomes) where outcome.succeeded {
            let packageDirectory = installer.modelsDirectory.appendingPathComponent(package.id, isDirectory: true)
            for line in RequiredModels.writeRecallCompression(package, packageDirectory: packageDirectory,
                                                              settingsDirectory: settingsDirectory) {
                print("  \(line)")
            }
        }
        print("  \(ModelNotices.place(modelsDirectory: installer.modelsDirectory, payloadDirectories: installer.payloadDirectories).line)")
        print("  \(ShippedModelsManifest.place(modelsDirectory: installer.modelsDirectory, payloadDirectories: installer.payloadDirectories).line)")
        return outcomes.allSatisfy(\.succeeded)
    }
}
