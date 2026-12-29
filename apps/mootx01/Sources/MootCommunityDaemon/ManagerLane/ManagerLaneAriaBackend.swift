// ManagerLaneAriaBackend.swift
//
// The manager lane's backend over AriaMCP: admitted JSON-RPC calls go to one
// manager-lane dispatcher, the hosted-estates method and the two GET routes are
// answered from the daemon's estate kit and host roster.

import AriaMCP
import Foundation
import GeniusLocusKit
import LoopbackHTTP
import ServingLib

/// Serves what `ManagerLaneRouter` admits.
///
/// `managerLane.handle` serves every community endpoint and every provider
/// operation; `ManagerLaneScope` is the gate, applied by the router before this
/// backend is reached.
///
/// A community-only daemon has no tooling, so the hosted-estates method and the
/// GET routes read through `estateKit` with the first rostered host as the default
/// estate and no registered estates. An id-less call to the method is a
/// notification and gets no reply. With an empty roster the method answers an
/// internal error and the GET routes 404 `{"error":"not_found"}`, as 4242's routes
/// do with no estate source.
public struct ManagerLaneAriaBackend: ManagerLaneBackend {
    private let managerLane: ARIA_MCPDispatcher
    private let estateKit: GeniusLocusKit
    private let estateHosts: [EstateHostStatus]

    /// - Parameters:
    ///   - estateKit: The kit the rostered estates are open in.
    ///   - estateHosts: One status per host, the default host first.
    public init(managerLane: ARIA_MCPDispatcher, estateKit: GeniusLocusKit, estateHosts: [EstateHostStatus]) {
        self.managerLane = managerLane
        self.estateKit = estateKit
        self.estateHosts = estateHosts
    }

    public func isCommunityTool(_ name: String) -> Bool {
        managerLane.communityHandler?.isCommunityTool(name) ?? false
    }

    public func handle(_ request: JSONRPCRequest) async -> JSONRPCResponse? {
        guard request.method == ServingProfile.mootx01.hostedEstatesMethod else {
            return await managerLane.handle(request)
        }
        return await hostedEstates(request)
    }

    public func latticeResponse() async -> HTTPResponse {
        guard let defaultHost = estateHosts.first else { return Self.notFound }
        let snapshot = await HTTPServer.latticeSnapshot(kit: estateKit, estate: defaultHost.handle)
        return HTTPResponse.json(status: snapshot.status, body: snapshot.body)
    }

    public func adminEstatesResponse() async -> HTTPResponse {
        guard let defaultHost = estateHosts.first else { return Self.notFound }
        let snapshot = await HTTPServer.adminEstatesSnapshot(
            kit: estateKit, defaultEstate: defaultHost.handle, registeredEstates: [], estateHosts: estateHosts)
        return HTTPResponse.json(status: snapshot.status, body: snapshot.body)
    }

    /// A call with no id is a notification and gets no reply, params or not; a call
    /// with an id (`.null` included) and params present is invalid params; an empty
    /// roster is an internal error, never an empty listing.
    private func hostedEstates(_ request: JSONRPCRequest) async -> JSONRPCResponse? {
        guard let id = request.id else { return nil }
        guard request.params == nil else {
            return .failure(
                id, JSONRPCError(code: JSONRPCErrorCode.invalidParams, message: "Invalid hosted estates request"))
        }
        guard let defaultHost = estateHosts.first else {
            return .failure(id, JSONRPCError(code: JSONRPCErrorCode.internalError, message: "Hosted estates unavailable"))
        }
        let listing = await HTTPServer.hostedEstatesListing(
            kit: estateKit, defaultEstate: defaultHost.handle, registeredEstates: [], estateHosts: estateHosts)
        return .ok(id, listing)
    }

    private static let notFound = HTTPResponse.json(status: 404, body: Data(#"{"error":"not_found"}"#.utf8))
}
