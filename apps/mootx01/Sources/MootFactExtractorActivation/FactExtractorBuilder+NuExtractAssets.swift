import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import GeniusLocusKit
import MootProductIdentity

extension FactExtractorBuilder {
    struct NuExtractAssets {
        let assetURL: URL
        let tokenizerURL: URL
        let modelVersion: String
    }

    static func resolveNuExtractAssets(
        settings: MootProductIdentity.Settings,
        settingsDirectory: URL,
        executableURL: URL
    ) -> NuExtractAssets? {
        let configuredAsset = settings.factExtractionCoreAIAsset
        let configuredTokenizer = settings.factExtractionCoreAITokenizer
        if configuredAsset != nil || configuredTokenizer != nil {
            guard let configuredAsset, let configuredTokenizer else { return nil }
            return NuExtractAssets(
                assetURL: URL(fileURLWithPath: configuredAsset),
                tokenizerURL: URL(fileURLWithPath: configuredTokenizer),
                modelVersion: settings.factExtractionModelVersion ?? bundledModelVersion)
        }

        // The configured directory, then the installed share, through the
        // installed-share resolver. `executableURL` is this process's
        // executable (the CLI, or the daemon provider bundle's), whose install
        // directory holds the share beside it.
        let candidates = MootProductIdentity.InstalledShare.modelSearchDirectories(
            modelID: bundledModelID, configurationDirectory: settingsDirectory,
            executableURL: executableURL)
        let fileManager = FileManager.default
        for directory in candidates {
            let asset = directory.appendingPathComponent(
                bundledCoreAIAssetName, isDirectory: true)
            let tokenizer = directory.appendingPathComponent(
                bundledTokenizerName, isDirectory: false)
            var assetIsDirectory: ObjCBool = false
            guard fileManager.fileExists(
                    atPath: asset.path, isDirectory: &assetIsDirectory),
                  assetIsDirectory.boolValue,
                  fileManager.isReadableFile(atPath: tokenizer.path) else { continue }
            return NuExtractAssets(
                assetURL: asset,
                tokenizerURL: tokenizer,
                modelVersion: settings.factExtractionModelVersion ?? bundledModelVersion)
        }
        return nil
    }
}
