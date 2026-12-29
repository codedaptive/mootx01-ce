import Foundation

public enum CodexMemoryDisable {
    public static func run(homeDirectory: URL, environment: [String: String]) throws -> Outcome {
        let jsonURL = CodexMemoryPaths.configuration(homeDirectory: homeDirectory)
        guard FileManager.default.fileExists(atPath: jsonURL.path) else { return .alreadyDisabled }
        var feature: CodexMemoryConfiguration
        do {
            feature = try JSONDecoder().decode(CodexMemoryConfiguration.self, from: Data(contentsOf: jsonURL))
        } catch {
            throw Failure.unreadableSnapshot(path: jsonURL.path)
        }
        guard feature.enabled else { return .alreadyDisabled }
        let outcome = try restoreNativeMemory(
            feature, homeDirectory: homeDirectory, environment: environment)
        feature.enabled = false
        feature.automaticRecall = false
        feature.nativeMemorySnapshot = nil
        do {
            try CodexMemoryStore.save(feature, homeDirectory: homeDirectory)
        } catch {
            throw Failure.writeFailed(path: jsonURL.path)
        }
        return outcome
    }

    private static func restoreNativeMemory(
        _ feature: CodexMemoryConfiguration, homeDirectory: URL, environment: [String: String]
    ) throws -> Outcome {
        guard feature.mode == .mootOnly else { return .disabled }
        guard let snapshot = feature.nativeMemorySnapshot else { return .snapshotMissing }
        let codexURL = CodexMemoryPaths.codexConfig(homeDirectory: homeDirectory, environment: environment)
        guard FileManager.default.fileExists(atPath: codexURL.path) else {
            return .codexConfigAbsent(codexConfig: codexURL.path)
        }
        guard let text = try? String(contentsOf: codexURL, encoding: .utf8) else {
            throw Failure.unreadableCodexConfig(path: codexURL.path)
        }
        guard FileManager.default.isWritableFile(atPath: codexURL.path) else {
            throw Failure.unwritableCodexConfig(path: codexURL.path)
        }
        do {
            try CodexConfigWriter.write(CodexNativeMemorySettings.restore(snapshot, in: text), to: codexURL)
        } catch {
            throw Failure.writeFailed(path: codexURL.path)
        }
        return .restored(codexConfig: codexURL.path)
    }
}
