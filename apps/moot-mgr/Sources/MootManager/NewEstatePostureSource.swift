// NewEstatePostureSource.swift
//
// Where the admin engine reads a new SQLite estate's posture from, and the read itself.

import Foundation
import MootProductIdentity
import OSLog
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitInMemory

/// Where the engine reads the posture of a new SQLite admin estate from.
public enum NewEstatePostureSource: Sendable, Equatable {
    /// The `estate.json` `encryption` value of the catalog record named `default`
    /// (S-222), read through the estate catalog at each create and at each host
    /// start. This is what the production host uses.
    case defaultEstate
    /// Always encrypted. Reads nothing.
    case encrypted

    public func resolve() -> NewEstatePosture {
        switch self {
        case .encrypted:
            return .encrypted
        case .defaultEstate:
            do {
                let catalog = try EstateCatalog.load()
                guard let record = catalog.record(named: EstateCatalog.defaultName) else {
                    postureLogger.info("no catalog record named default; new estates are encrypted")
                    return .encrypted
                }
                switch try EstateCatalog.readManifest(of: record).encryption {
                case .off: return .off
                case .plaintext: return .plaintext
                case .encrypted: return .encrypted
                }
            } catch {
                postureLogger.info("default estate posture unreadable; new estates are encrypted: \(String(describing: error), privacy: .private)")
                return .encrypted
            }
        }
    }
}

/// Logger for the posture read, which runs outside any actor.
private let postureLogger = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootManager.EstatePosture")
