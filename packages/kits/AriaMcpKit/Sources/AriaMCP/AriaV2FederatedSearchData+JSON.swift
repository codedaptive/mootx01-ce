// AriaV2FederatedSearchData+JSON.swift — the federated contribution's wire object.

import AriaMCPWire
import Foundation
import ServingLib

extension AriaV2FederatedSearchData {
    var json: JSONValue {
        .object([
            "source_estate_id": .string(AriaV2ArgumentDecoder.canonicalUUID(sourceEstateID)),
            "requester_estate_id": .string(AriaV2ArgumentDecoder.canonicalUUID(requesterEstateID)),
            "grant_id": .string(AriaV2ArgumentDecoder.canonicalUUID(grantID)),
            "results": .array(results.map(\.json)),
        ])
    }
}
