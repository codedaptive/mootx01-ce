// ServeCommand+LiveResident.swift
//
// ServeCommand's live-resident lookup and loopback liveness probe.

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
    /// The live resident serving this estate, or nil: the estate's own
    /// marker names a live mootx01 process other than us with the marker's
    /// pid AND start token (`ResidentMarker.namesLiveResident`), and carries
    /// the port it bound. The marker lives in the estate directory, so it can
    /// only ever describe THIS estate. macOS only (stdio→resident forwarding
    /// is a desktop concern; iOS has no resident daemon).
    #if os(macOS)
    static func liveResident(pidURL: URL) -> ResidentMarker? {
        guard let marker = ResidentMarker.read(at: pidURL), marker.namesLiveResident else { return nil }
        return marker
    }

    /// True when a resident is actually answering on the loopback port — one quick
    /// JSON-RPC POST with a short timeout (liveness). A port probe, not a PID
    /// check: it confirms the daemon is genuinely serving. The caller falls back to a
    /// direct open when the estate marker is stale.
    static func residentReachable(port: Int) async -> Bool {
        guard let url = URL(string: "http://127.0.0.1:\(port)") else { return false }
        var request = URLRequest(url: url, timeoutInterval: 1.5)
        request.httpMethod = "POST"
        request.setValue("application/json", forHTTPHeaderField: "Content-Type")
        request.httpBody = Data("{}".utf8)
        let session = URLSession(configuration: .ephemeral)
        return (try? await session.data(for: request)) != nil
    }
    #endif
}

#endif
