import Foundation

public enum HarnessMemorySettings {

    public static let autoMemoryKey = "autoMemoryEnabled"

    public static func hookCommandPath(homeDirectory: URL) -> String {
        HarnessMemoryPaths.hookScriptURL(homeDirectory: homeDirectory).path
    }

    @discardableResult
    public static func enable(settingsURL: URL, homeDirectory: URL) throws -> Bool {
        try enable(settingsURL: settingsURL, homeDirectory: homeDirectory, now: Date())
    }

    @discardableResult
    static func enable(settingsURL: URL, homeDirectory: URL, now: Date) throws -> Bool {
        let hookPath = hookCommandPath(homeDirectory: homeDirectory)
        var root = try readSettingsStrict(at: settingsURL)

        let alreadyDisabled = root[autoMemoryKey] as? Bool == false
        let hookPresent = hasHookEntry(in: root, commandPath: hookPath)
        guard !alreadyDisabled || !hookPresent else { return false }

        try backupIfPresent(settingsURL: settingsURL, now: now)

        if !alreadyDisabled {
            root[autoMemoryKey] = false
        }
        if !hookPresent {
            root = addHookEntry(to: root, commandPath: hookPath)
        }

        try writeSettings(root, to: settingsURL)
        return true
    }

    @discardableResult
    public static func disable(settingsURL: URL, homeDirectory: URL) throws -> Bool {
        try disable(settingsURL: settingsURL, homeDirectory: homeDirectory, now: Date())
    }

    @discardableResult
    static func disable(settingsURL: URL, homeDirectory: URL, now: Date) throws -> Bool {
        guard FileManager.default.fileExists(atPath: settingsURL.path) else { return false }
        let hookPath = hookCommandPath(homeDirectory: homeDirectory)
        var root = try readSettingsStrict(at: settingsURL)

        let autoMemoryOff = isJSONFalse(root[autoMemoryKey])
        let hookPresent = hasHookEntry(in: root, commandPath: hookPath)
        guard autoMemoryOff || hookPresent else { return false }

        if autoMemoryOff { root.removeValue(forKey: autoMemoryKey) }
        if hookPresent { root = removeHookEntry(from: root, commandPath: hookPath) }

        try backupIfPresent(settingsURL: settingsURL, now: now)
        try writeSettings(root, to: settingsURL)
        return true
    }

    private static func isJSONFalse(_ value: Any?) -> Bool {
        guard let number = value as? NSNumber else { return false }
        return CFGetTypeID(number) == CFBooleanGetTypeID() && !number.boolValue
    }
}
