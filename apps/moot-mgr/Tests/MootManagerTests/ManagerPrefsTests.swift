import Foundation
import Testing
@testable import MootManager

@Suite struct ManagerPrefsTests {
    struct DecodeRow: Sendable, CustomTestStringConvertible {
        let json: String?
        let retentionWindow: TimeInterval?
        let topologyDefaultView: String?
        var testDescription: String { json ?? "<no file>" }
    }

    @Test(arguments: [
        DecodeRow(json: nil, retentionWindow: nil, topologyDefaultView: nil),
        DecodeRow(json: "", retentionWindow: nil, topologyDefaultView: nil),
        DecodeRow(json: "not json", retentionWindow: nil, topologyDefaultView: nil),
        DecodeRow(json: "[]", retentionWindow: nil, topologyDefaultView: nil),
        DecodeRow(json: "{}", retentionWindow: nil, topologyDefaultView: nil),
        DecodeRow(json: #"{"retentionWindow":3600}"#, retentionWindow: 3600, topologyDefaultView: nil),
        DecodeRow(json: #"{"retentionWindow":2520.5}"#, retentionWindow: nil, topologyDefaultView: nil),
        DecodeRow(json: #"{"retentionWindow":3600.0}"#, retentionWindow: 3600, topologyDefaultView: nil),
        DecodeRow(json: #"{"retentionWindow":1e300}"#, retentionWindow: nil, topologyDefaultView: nil),
        DecodeRow(json: #"{"retentionWindow":3600,"topologyDefaultView":"b"}"#,
                  retentionWindow: 3600, topologyDefaultView: "b"),
        DecodeRow(json: #"{"topologyDefaultView":"zz"}"#, retentionWindow: nil, topologyDefaultView: "zz"),
        DecodeRow(json: #"{"retentionWindow":0,"topologyDefaultView":"b"}"#, retentionWindow: nil, topologyDefaultView: "b"),
        DecodeRow(json: #"{"retentionWindow":-60,"topologyDefaultView":"b"}"#, retentionWindow: nil, topologyDefaultView: "b"),
        DecodeRow(json: #"{"retentionWindow":"3600","topologyDefaultView":"b"}"#, retentionWindow: nil, topologyDefaultView: "b"),
        DecodeRow(json: #"{"retentionWindow":true,"topologyDefaultView":"b"}"#, retentionWindow: nil, topologyDefaultView: "b"),
        DecodeRow(json: #"{"retentionWindow":null,"topologyDefaultView":"b"}"#, retentionWindow: nil, topologyDefaultView: "b"),
        DecodeRow(json: #"{"retentionWindow":60,"topologyDefaultView":7}"#, retentionWindow: 60, topologyDefaultView: nil),
        DecodeRow(json: #"{"retentionWindow":60,"topologyDefaultView":["b"]}"#, retentionWindow: 60, topologyDefaultView: nil),
        DecodeRow(json: #"{"retentionWindow":60,"other":"x"}"#, retentionWindow: 60, topologyDefaultView: nil),
    ])
    func decode(row: DecodeRow) {
        let prefs = ManagerPrefs.decode(row.json.map { Data($0.utf8) })
        #expect(prefs.retentionWindow == row.retentionWindow)
        #expect(prefs.topologyDefaultView == row.topologyDefaultView)
    }

    struct EncodeRow: Sendable, CustomTestStringConvertible {
        let retentionWindow: TimeInterval?
        let topologyDefaultView: String?
        let json: String
        var testDescription: String { json }
    }

    @Test(arguments: [
        EncodeRow(retentionWindow: nil, topologyDefaultView: nil, json: "{}"),
        EncodeRow(retentionWindow: 3600, topologyDefaultView: nil, json: #"{"retentionWindow":3600}"#),
        EncodeRow(retentionWindow: nil, topologyDefaultView: "b", json: #"{"topologyDefaultView":"b"}"#),
        EncodeRow(retentionWindow: 3600, topologyDefaultView: "b",
                  json: #"{"retentionWindow":3600,"topologyDefaultView":"b"}"#),
    ])
    func encoded(row: EncodeRow) {
        let prefs = ManagerPrefs(retentionWindow: row.retentionWindow, topologyDefaultView: row.topologyDefaultView)
        #expect(String(decoding: prefs.encoded(), as: UTF8.self) == row.json)
        #expect(ManagerPrefs.decode(prefs.encoded()) == prefs)
    }
}
