// GeniusLocusKit+setModelDirectoryResolver.swift
//
// Installs the model-directory resolver (encoder activation: GeniusLocusKit+EncoderActivation.swift).

import Foundation
import MootProductIdentity
import OSLog
import CorpusKit
import LocusKit
import CorpusKitProviders

public extension GeniusLocusKit {

    /// Install the model-directory resolver used by every later activation, then retry
    /// activation, without seeding, on every open estate whose span lane is off for want
    /// of an encoder and is not dead.
    func setModelDirectoryResolver(_ resolver: any ModelDirectoryResolving) async {
        modelDirectoryResolver = resolver
        await retryLaneOffActivation()
    }
}
