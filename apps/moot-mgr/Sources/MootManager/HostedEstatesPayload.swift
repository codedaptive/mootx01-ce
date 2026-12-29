// HostedEstatesPayload.swift
//
// The body of `GET /api/lane/hosted-estates` (MOOT_MGR_SPEC §17, feature 3):
// the estates the daemon hosts, read from the `result` of its
// `mootx01/host/hosted-estates` method. Only the six string fields of each
// entry pass through; every other key the daemon sends is dropped.

import Foundation

/// The hosted-estates listing the page renders. The daemon lists its default
/// estate first, so `isDefault` is true for the first entry only. Order and the
/// mount and duty states are kept as the daemon sent them.
struct HostedEstatesPayload: Encodable, Equatable {
    let estates: [Entry]

    /// One hosted estate.
    struct Entry: Encodable, Equatable {
        let estateUUID: String
        let estateName: String
        let kind: String
        let backend: String
        let mountState: String
        let dutyState: String
        let isDefault: Bool
    }

    /// Read a `mootx01/host/hosted-estates` result. Nil unless it is a JSON
    /// object whose `hosted` is an array of objects that each carry the six
    /// fields as strings.
    init?(result: Data) {
        guard let listing = try? JSONDecoder().decode(Listing.self, from: result) else { return nil }
        estates = listing.hosted.enumerated().map { index, hosted in
            Entry(estateUUID: hosted.estateUUID, estateName: hosted.estateName, kind: hosted.kind,
                  backend: hosted.backend, mountState: hosted.mountState, dutyState: hosted.dutyState,
                  isDefault: index == 0)
        }
    }

    /// The daemon's result shape; decoding refuses a missing field or a non-string.
    private struct Listing: Decodable {
        struct Hosted: Decodable {
            let estateUUID: String
            let estateName: String
            let kind: String
            let backend: String
            let mountState: String
            let dutyState: String
        }
        let hosted: [Hosted]
    }
}
