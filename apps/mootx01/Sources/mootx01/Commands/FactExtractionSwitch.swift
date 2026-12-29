import ArgumentParser
import Foundation
import GeniusLocusKit

enum FactExtractionSwitch {
    static let key = FactDerivationAdapter.taskID

    static func enabled(parsing value: String) throws -> Bool {
        switch value {
        case "on": return true
        case "off": return false
        default: throw ValidationError("invalid value '\(value)' for '\(key)'; allowed: on, off")
        }
    }

    static func line(enabled: Bool) -> String {
        "\(key) \(enabled ? "on" : "off")"
    }

    static func read(kit: GeniusLocusKit, handle: EstateHandle) async throws -> Bool {
        try await kit.featurePreference(taskID: key, for: handle).enabled
    }

    static func write(enabled: Bool, kit: GeniusLocusKit, handle: EstateHandle, now: Date) async throws -> Bool {
        try await kit.setFactExtractionEnabled(enabled, for: handle, now: now)
        return try await read(kit: kit, handle: handle)
    }
}
