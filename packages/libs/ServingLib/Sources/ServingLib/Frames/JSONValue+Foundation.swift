import Foundation

extension JSONValue {

    public static func from(_ any: Any) throws -> JSONValue {
        if any is NSNull {
            return .null
        }
        if let n = any as? NSNumber {
            if CFGetTypeID(n) == CFBooleanGetTypeID() {
                return .bool(n.boolValue)
            }
            let asInt = n.int64Value
            let asDouble = Self.correctlyRoundedDouble(n)
            guard asDouble.isFinite else { throw JSONValueError.unsupportedType("non-finite number") }
            if Double(asInt) == asDouble {
                let typeCode = String(cString: n.objCType)
                if typeCode == "d" || typeCode == "f" {
                    return .double(asDouble)
                }
                return .integer(asInt)
            }
            return .double(asDouble)
        }
        if let s = any as? String {
            return .string(s)
        }
        if let arr = any as? [Any] {
            return try walkedArray(arr, nestingLevel: 1)
        }
        if let obj = any as? [String: Any] {
            return try walkedObject(obj, nestingLevel: 1)
        }
        throw JSONValueError.unsupportedType(String(describing: type(of: any)))
    }

    static func correctlyRoundedDouble(_ n: NSNumber) -> Double {
        if let decimal = n as? NSDecimalNumber, let exact = Double(decimal.stringValue) { return exact }
        return n.doubleValue
    }

    public var foundationObject: Any {
        switch self {
        case .null:
            return NSNull()
        case .bool(let b):
            return NSNumber(value: b)
        case .integer(let i):
            return NSNumber(value: i)
        case .double(let d):
            return d.isFinite ? NSNumber(value: d) : NSNull()
        case .string(let s):
            return s
        case .array(let arr):
            return arr.map { $0.foundationObject }
        case .object(let dict):
            var out: [String: Any] = [:]
            out.reserveCapacity(dict.count)
            for (key, value) in dict {
                out[key] = value.foundationObject
            }
            return out
        }
    }

    public static func parse(_ data: Data) throws -> JSONValue {
        try drainingAutoreleasePool {
            try JSONUTF8Gate.requireUTF8(in: data)
            try JSONRawNestingScan.requireAcceptedNesting(in: data)
            let any = try JSONSerialization.jsonObject(with: data, options: [.fragmentsAllowed])
            return try JSONValue.from(any)
        }
    }
}
