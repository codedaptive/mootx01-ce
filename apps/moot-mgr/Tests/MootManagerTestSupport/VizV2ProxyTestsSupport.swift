// VizV2ProxyTestsSupport.swift
//
// The JSON helper the unit wire-shape suites (CommunityEnrichmentTests, EventDrawerIdTests,
// GraphCreatedTsTests, GraphNodeCodesTests, GraphTombstonedTsTests) and the integration
// VizV2ProxyTests, which read a started manager's store, use.

import Foundation
@testable import MootManager

/// Decode encoded payload JSON into a JSONSerialization dictionary so tests can
/// distinguish "key absent" from "key present with null" (NSNull).
func jsonDict<T: Encodable>(_ value: T) throws -> [String: Any] {
    let data = try APIJSON.encode(value)
    return (try JSONSerialization.jsonObject(with: data) as? [String: Any]) ?? [:]
}
