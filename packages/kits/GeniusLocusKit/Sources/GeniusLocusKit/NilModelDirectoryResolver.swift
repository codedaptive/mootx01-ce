// NilModelDirectoryResolver.swift
//
// The default model-directory resolver (encoder activation: GeniusLocusKit+EncoderActivation.swift).

import Foundation
import MootProductIdentity
import OSLog
import CorpusKit
import LocusKit
import CorpusKitProviders

/// The default resolver: no model directories on this device.
public struct NilModelDirectoryResolver: ModelDirectoryResolving {
    /// Create the resolver.
    public init() {}
    public func encoderModelDirectory(for modelID: String) -> URL? { nil }
}
