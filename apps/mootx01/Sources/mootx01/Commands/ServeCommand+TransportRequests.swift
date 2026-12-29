// ServeCommand+TransportRequests.swift

#if os(macOS)
import Foundation
import Security
import ArgumentParser
import AriaMCP
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import MootInstallerCore
import MootEstateOpen
import MootProductIdentity
import AriaResident
import FactExtractionKit
import FactExtractionKitProviders
import MootFactExtractorActivation
import Darwin

extension ServeCommand {
    static func requestsResidentTransport(flag: String?, environment: [String: String]) -> Bool {
        flag != nil || AriaResident.parseHTTPPort(banner: "mootx01", raw: environment["MOOTX01_HTTP_PORT"]) != .unset
    }
}

#endif
