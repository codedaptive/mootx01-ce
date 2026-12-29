// RemoteWakeParserTests.swift
//
// Tests for the remote-wake notification payload parser
// (CloudKitSyncEngine.cloudKitZoneName(from:)). The payload builder here is
// also used by RemoteWakeIntegrationTests.swift. Split from ZoneSubscriptionTests.swift.

@testable import ConvergenceKitCloudKitTestSupport

import Testing
import Foundation
import CloudKit
import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory
@testable import ConvergenceKitCloudKit

// MARK: - Suite 2: Notification payload parser

@Suite("RemoteWake — notification payload parser")
struct RemoteWakeParserTests {

    // MARK: - Helpers

    /// Build a minimal CloudKit zone-subscription silent-push payload.
    ///
    /// The format mirrors the CloudKit APS payload for a CKRecordZoneSubscription
    /// with `shouldSendContentAvailable: true`:
    ///   userInfo["ck"]["met"]["zid"] = zone name
    static func payload(zoneName: String, cid: String = "iCloud.com.test") -> [AnyHashable: Any] {
        [
            "aps": ["content-available": 1] as [String: Any],
            "ck": [
                "nid": "test-notification-id",
                "nt": 2,             // CKNotificationType.recordZone
                "cid": cid,
                "met": [
                    "zid": zoneName,
                    "zeid": "_defaultOwner"
                ] as [String: Any]
            ] as [String: Any]
        ]
    }

    // MARK: - Tests

    @Test("valid zone payload extracts the zone name")
    func validPayloadExtractsZone() {
        let zoneName = "MyTestZone"
        let userInfo = Self.payload(zoneName: zoneName)
        let extracted = CloudKitSyncEngine.cloudKitZoneName(from: userInfo)
        #expect(extracted == zoneName,
                "zone name must be extracted from ck.met.zid")
    }

    @Test("payload without ck key returns nil")
    func missingCKKeyReturnsNil() {
        let userInfo: [AnyHashable: Any] = ["aps": ["content-available": 1] as [String: Any]]
        let extracted = CloudKitSyncEngine.cloudKitZoneName(from: userInfo)
        #expect(extracted == nil, "non-CloudKit payload must return nil")
    }

    @Test("payload without met key returns nil")
    func missingMetKeyReturnsNil() {
        let userInfo: [AnyHashable: Any] = [
            "ck": ["nid": "x", "nt": 2] as [String: Any]
        ]
        let extracted = CloudKitSyncEngine.cloudKitZoneName(from: userInfo)
        #expect(extracted == nil, "payload without met sub-dict must return nil")
    }

    @Test("payload without zid key returns nil")
    func missingZidKeyReturnsNil() {
        let userInfo: [AnyHashable: Any] = [
            "ck": [
                "nid": "x",
                "nt": 2,
                "met": ["zeid": "_defaultOwner"] as [String: Any]
            ] as [String: Any]
        ]
        let extracted = CloudKitSyncEngine.cloudKitZoneName(from: userInfo)
        #expect(extracted == nil, "payload without zid must return nil")
    }

    @Test("empty zid value returns nil")
    func emptyZidReturnsNil() {
        let userInfo: [AnyHashable: Any] = [
            "ck": [
                "nid": "x",
                "nt": 2,
                "met": ["zid": "", "zeid": "_defaultOwner"] as [String: Any]
            ] as [String: Any]
        ]
        let extracted = CloudKitSyncEngine.cloudKitZoneName(from: userInfo)
        #expect(extracted == nil, "empty zone name must be rejected")
    }

    @Test("wrong-type zid value returns nil")
    func wrongTypeZidReturnsNil() {
        let userInfo: [AnyHashable: Any] = [
            "ck": [
                "nid": "x",
                "nt": 2,
                "met": ["zid": 42, "zeid": "_defaultOwner"] as [String: Any]
            ] as [String: Any]
        ]
        let extracted = CloudKitSyncEngine.cloudKitZoneName(from: userInfo)
        #expect(extracted == nil, "a non-String zone name must be rejected")
    }

    @Test("empty dict returns nil")
    func emptyDictReturnsNil() {
        let extracted = CloudKitSyncEngine.cloudKitZoneName(from: [:])
        #expect(extracted == nil, "empty userInfo must return nil")
    }
}
