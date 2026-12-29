import Foundation

extension JSONValue {

    public static let deepestAcceptedNesting = 127

    static func walkedArray(_ array: [Any], nestingLevel level: Int) throws -> JSONValue {
        try requireAcceptedNesting(level)
        return .array(try array.map { try walkedElement($0, nestingLevel: level + 1) })
    }

    static func walkedObject(_ object: [String: Any], nestingLevel level: Int) throws -> JSONValue {
        try requireAcceptedNesting(level)
        var out: [String: JSONValue] = [:]
        out.reserveCapacity(object.count)
        for (key, value) in object {
            out[key] = try walkedElement(value, nestingLevel: level + 1)
        }
        return .object(out)
    }

    private static func walkedElement(_ any: Any, nestingLevel level: Int) throws -> JSONValue {
        if let array = any as? [Any] {
            return try walkedArray(array, nestingLevel: level)
        }
        if let object = any as? [String: Any] {
            return try walkedObject(object, nestingLevel: level)
        }
        return try from(any)
    }

    private static func requireAcceptedNesting(_ level: Int) throws {
        guard level <= deepestAcceptedNesting else {
            throw JSONValueError.nestingTooDeep(deepestAccepted: deepestAcceptedNesting)
        }
    }
}
