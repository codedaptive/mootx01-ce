import Foundation
import ModelRuntimeKitProviders
import MootFactExtractorActivation
import MootProductIdentity

extension ModelsCommand {
    /// The running binary, whose install directory holds the shipped models
    /// manifest.
    static func executableURL() -> URL? {
        #if os(macOS)
        ServeCommand.resolvedCurrentExecutableURL()
        #else
        Bundle.main.executableURL
        #endif
    }

    static func installShippedDefaults(settingsDirectory: URL, executableURL: URL,
                                       fetch: @escaping ModelPackageInstaller.Fetch = ModelPackageInstaller.systemFetch,
                                       compiledCacheRoot: URL? = nil,
                                       compile: ((URL, String?) -> ModelPackageInstaller.CompilePackage)? =
                                           MootAICompileRun.package(executableURL:coreAIPrecision:))
        async -> (succeeded: Bool, lines: [String]) {
        let manifestURL = ModelsManifest.defaultURL(executableURL: executableURL)
        guard FileManager.default.fileExists(atPath: manifestURL.path) else { return (true, ["✓ model packages: no models manifest"]) }
        let manifest: ModelsManifest
        do { manifest = try await ModelsManifest.load(manifestURL.path) } catch {
            return (false, ["✗ model packages: the models manifest is refused: \(error)"])
        }
        let installer = Self.installer(settingsDirectory: settingsDirectory, fetch: fetch, compiledCacheRoot: compiledCacheRoot,
            compile: compile?(executableURL, MootProductIdentity.Settings.load(
                configurationDirectory: settingsDirectory).factExtractionCoreAIPrecision))
        let outcomes = await installer.installDefaults(manifest)
        guard !outcomes.isEmpty else { return (true, ["✓ model packages: the models manifest names no default package"]) }
        var lines: [String] = []
        for (outcome, entry) in zip(outcomes, ModelPackageInstaller.defaultEntries(manifest)) {
            lines.append(await installer.line(after: outcome, entry: entry, selectorDirectory: nil))
        }
        return (outcomes.allSatisfy(\.succeeded), lines)
    }

    static func installer(settingsDirectory: URL,
                          fetch: @escaping ModelPackageInstaller.Fetch = ModelPackageInstaller.systemFetch,
                          compiledCacheRoot: URL? = nil,
                          compile: ModelPackageInstaller.CompilePackage? = nil) -> ModelPackageInstaller {
        #if os(macOS) && canImport(CoreAI)
        ModelPackageInstaller(settingsDirectory: settingsDirectory, runtime: "coreai",
            validate: { kind, directory, selector in
                do {
                    return try ProcessModelRuntime.validateInstalledPackage(kind: kind, directory: directory,
                        selectorDirectory: selector, coreAIPrecision: MootProductIdentity.Settings.load(
                            configurationDirectory: settingsDirectory).factExtractionCoreAIPrecision)
                } catch { throw ModelInstallError(ProcessModelRuntime.refusalReason(error)) }
            },
            keys: { kind, directory in try ProcessModelRuntime.installedPackageKeys(kind: kind, directory: directory) },
            fetch: fetch,
            clearCompiledCache: { directory in
                try CoreAICompiledCache.clear(package: directory, root: compiledCacheRoot ?? CoreAICompiledCache.defaultRoot)
            },
            compile: compile)
        #else
        ModelPackageInstaller(settingsDirectory: settingsDirectory, runtime: "coreai",
            validate: { _, _, _ in throw ModelInstallError("this build has no Core AI runtime to validate a model package") },
            keys: { _, _ in [:] },
            fetch: fetch,
            clearCompiledCache: { _ in })
        #endif
    }
}
