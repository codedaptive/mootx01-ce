// ModelDirectoryResolving.swift
//
// Resolves a model's on-disk directory (encoder activation: GeniusLocusKit+EncoderActivation.swift).

import Foundation
import MootProductIdentity
import OSLog
import CorpusKit
import LocusKit
import CorpusKitProviders

/// Resolves the on-disk directory holding a model's assets (`vocab.txt`
/// plus the compiled model). The bundling unit supplies the production
/// conformer; the default resolver returns `nil` for every id, which the
/// lifecycle treats as "model unavailable".
public protocol ModelDirectoryResolving: Sendable {
    /// Directory for `modelID`, or `nil` when this device has no copy.
    func encoderModelDirectory(for modelID: String) -> URL?
}
