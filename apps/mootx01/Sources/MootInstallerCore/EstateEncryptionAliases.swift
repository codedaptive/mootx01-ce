// EstateEncryptionAliases.swift
//
// The type alias for estate encryption.
//
// `EstateEncryptionMigrator` is the namespace from the EstateEncryption
// library (shared with the benchmark harness); the app's commands use it
// under this name. Its launchd production seam is
// EstateEncryptionMigrator+DaemonControl.swift.

import EstateEncryption
import Foundation

/// The conversion namespace, as the app's commands name it.
public typealias EstateEncryptionMigrator = EstateEncryption.EstateEncryptionMigrator
