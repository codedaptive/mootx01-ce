// ModelInstallError.swift
//
// Why a manifest or a model install was refused, as one line.

import Foundation
#if canImport(FoundationNetworking)
import FoundationNetworking
#endif
import ModelRuntimeKit
import MootInstallerCore
import MootProductIdentity

/// Why a manifest or an install was refused, as one line.
struct ModelInstallError: Error, Equatable, CustomStringConvertible {
    let reason: String
    /// The HTTP status of a fetch the server answered with something other
    /// than 200 (`CappedDownload`), nil for every other refusal. The
    /// required-model step reads a 404 as a release tag (or its asset) the
    /// repository does not carry.
    let httpStatus: Int?
    init(_ reason: String, httpStatus: Int? = nil) { self.reason = reason; self.httpStatus = httpStatus }
    var description: String { reason }
}
