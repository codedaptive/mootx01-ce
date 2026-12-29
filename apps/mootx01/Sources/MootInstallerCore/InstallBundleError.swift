// InstallBundleError.swift
//
// Why the embedded install bundle was refused.

import Foundation

public enum InstallBundleError: Error, Equatable {
    case ariaReleaseMismatch(bundle: String, executable: String)
    case missingAriaBundleIdentity(version: String)
}
