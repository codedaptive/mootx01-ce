// EstateKeyCustody+StartError.swift
//
// The error the host start throws when the estates directory's key cannot be used.

import Foundation
import PersistenceKit

extension EstateKeyCustody {
    /// `error`, from the key step of the host start, restated to name the estates
    /// directory it was for: `the estate key for <directory> cannot be used: <reason>`.
    ///
    /// Most key-store errors name no path; naming the directory matches the Rust start's
    /// error. The encrypted-estate refusal names the resolved directory, so the text can
    /// name it twice; the fatal line redacts both, as `ResidentHostConfig.privatePaths`
    /// lists the estates directory and its key directory.
    ///
    /// `backendUnavailable` stays `backendUnavailable`; every other error, including
    /// other `StorageError` cases such as `duplicateKey`, becomes `backendError`.
    static func startError(_ error: Error, directory: URL) -> StorageError {
        let text = "the estate key for \(directory.path) cannot be used: \(reason(of: error))"
        if case .backendUnavailable? = error as? StorageError {
            return .backendUnavailable(reason: text)
        }
        return .backendError(underlying: text)
    }
}
