// BundledModelDirectoryResolver.swift
//
// The production model-directory resolver (encoder activation: GeniusLocusKit+EncoderActivation.swift).

import Foundation
import MootProductIdentity
import OSLog
import CorpusKit
import LocusKit
import CorpusKitProviders

/// The production resolver: `CorpusKitProviders.ModelDirectoryResolver`,
/// which searches the configured directory (`<dataDirectory>/models/<id>`),
/// the app bundle's resource (the Mootx01-App targets), then the installed
/// share (`MootProductIdentity.InstalledShare`). Serve entry points install it with
/// `setModelDirectoryResolver(_:)` BEFORE the estate is opened and wired, so
/// `applyProvisionedEmbeddingProvider` can activate the encoder; without it
/// the kit keeps `NilModelDirectoryResolver` and every estate runs
/// lexical-only.
public struct BundledModelDirectoryResolver: ModelDirectoryResolving {
    /// The mootx01 configuration directory (search slot 1,
    /// `<dataDirectory>/models/<id>`).
    public let dataDirectory: URL

    /// Create the resolver over `dataDirectory`.
    public init(dataDirectory: URL) {
        self.dataDirectory = dataDirectory
    }

    public func encoderModelDirectory(for modelID: String) -> URL? {
        ModelDirectoryResolver.encoderModelDirectory(for: modelID, dataDirectory: dataDirectory)
    }
}
