// ManagerPrefs.swift: the manager's prefs sidecar (`<store-stem>-prefs.json`) as a value.

import Foundation

/// The prefs sidecar beside the stats store: one JSON object
/// `{"retentionWindow": <seconds>, "topologyDefaultView": "<view id>"}`, each key optional.
///
/// Pure: the manager reads the file, decodes it here, changes one key and writes
/// `encoded()` back, so a write of one key keeps the other.
public struct ManagerPrefs: Codable, Sendable, Equatable {
    /// The retention override in seconds; nil when unset.
    public var retentionWindow: TimeInterval?
    /// The stored topology default view id; nil when unset. Not checked against
    /// the known views here: `TopologyDefaultView.resolve` does that on read.
    public var topologyDefaultView: String?

    public init(retentionWindow: TimeInterval? = nil, topologyDefaultView: String? = nil) {
        self.retentionWindow = retentionWindow
        self.topologyDefaultView = topologyDefaultView
    }

    private enum CodingKeys: String, CodingKey {
        case retentionWindow, topologyDefaultView
    }

    /// Each key decodes on its own: a key of the wrong type reads as nil and
    /// leaves the other key intact. The window is kept only when it is a positive
    /// whole number that fits Int64 (3600 and 3600.0 alike); a fraction, zero, a
    /// negative or a value above Int64.max reads as nil.
    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        let window = try? c.decodeIfPresent(TimeInterval.self, forKey: .retentionWindow)
        retentionWindow = window.flatMap { $0 > 0 && Int64(exactly: $0) != nil ? $0 : nil }
        topologyDefaultView = try? c.decodeIfPresent(String.self, forKey: .topologyDefaultView)
    }

    /// Decode the sidecar's bytes. Never throws: absent data, bytes that are not
    /// a JSON object, or bad keys give nil for what cannot be read.
    public static func decode(_ data: Data?) -> ManagerPrefs {
        guard let data, let prefs = try? JSONDecoder().decode(ManagerPrefs.self, from: data) else {
            return ManagerPrefs()
        }
        return prefs
    }

    /// The sidecar's bytes: a key-sorted JSON object holding only the non-nil keys.
    /// Encoding fails only for a non-finite window, which JSON cannot carry; that
    /// writes an empty object.
    public func encoded() -> Data {
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys]
        return (try? encoder.encode(self)) ?? Data("{}".utf8)
    }
}
