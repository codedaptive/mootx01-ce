// HTTPServer+HostedEstates.swift

import AriaMCPWire
import GeniusLocusKit
import ServingLib

extension HTTPServer {
    /// The `{"hosted": [...]}` listing: the same rows, keys and order
    /// `adminEstatesSnapshot` encodes for the same arguments, as a `JSONValue`. It is
    /// the result the first-party hosted-estates method returns. The builder takes
    /// no transport, request or authentication.
    public static func hostedEstatesListing(
        kit: GeniusLocusKit,
        defaultEstate: EstateHandle,
        registeredEstates: [EstateHandle],
        estateHosts: [EstateHostStatus]
    ) async -> JSONValue {
        let entries = await adminEstateEntries(
            kit: kit,
            defaultHandle: defaultEstate,
            registered: registeredEstates,
            estateHosts: estateHosts
        )
        return .object(["hosted": .array(entries.map(\.jsonValue))])
    }

    /// The first-party hosted-estates method's `hostedEstatesListing`, or nil when
    /// the serve has no source for it.
    ///
    /// Tooling is preferred and supplies the set the admin listing shows. Without
    /// tooling, the listing reads the rostered estates through `estateKit`: the first
    /// rostered estate is the default and no registered estates are added. With
    /// neither source the caller answers an internal error, never an empty listing.
    static func hostedEstatesResult(
        dispatcher: ARIA_MCPDispatcher,
        estateHosts: [EstateHostStatus],
        estateKit: GeniusLocusKit?
    ) async -> JSONValue? {
        if let tooling = dispatcher.tooling {
            return await hostedEstatesListing(
                kit: tooling.kit,
                defaultEstate: tooling.handle,
                registeredEstates: tooling.registeredEstates,
                estateHosts: estateHosts
            )
        }
        guard let estateKit, let first = estateHosts.first else { return nil }
        return await hostedEstatesListing(
            kit: estateKit,
            defaultEstate: first.handle,
            registeredEstates: [],
            estateHosts: estateHosts
        )
    }
}
