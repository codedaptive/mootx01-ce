import Testing
import AriaMCPWire
import ServingLib

/// Minimal JSON Schema validator: checks `required`, `additionalProperties: false`,
/// and recurses into `items` for arrays and `properties` values for objects.
/// Only the constraints used by the ARIA v2 catalog outputSchemas are exercised.
package func validateJSONSchema(_ value: JSONValue, schema: JSONValue, path: String) {
    guard let s = schema.objectValue else {
        Issue.record("\(path): schema is not an object")
        return
    }

    // type check
    if let typeStr = s["type"]?.stringValue {
        switch typeStr {
        case "object":
            guard let obj = value.objectValue else {
                Issue.record("\(path): expected object, got \(value)")
                return
            }
            // required keys
            if let required = s["required"]?.arrayValue {
                for reqVal in required {
                    if let key = reqVal.stringValue {
                        #expect(obj[key] != nil, "\(path): required key \"\(key)\" is missing")
                    }
                }
            }
            // additionalProperties: false
            if s["additionalProperties"] == .bool(false),
               let props = s["properties"]?.objectValue {
                let declared = Set(props.keys)
                for key in obj.keys where !declared.contains(key) {
                    Issue.record("\(path): undeclared key \"\(key)\" violates additionalProperties:false; declared: \(declared.sorted())")
                }
                // recurse into declared properties
                for (key, propSchema) in props {
                    if let child = obj[key] {
                        validateJSONSchema(child, schema: propSchema, path: "\(path).\(key)")
                    }
                }
            }
        case "array":
            guard let arr = value.arrayValue else {
                Issue.record("\(path): expected array, got \(value)")
                return
            }
            if let itemSchema = s["items"] {
                for (i, item) in arr.enumerated() {
                    validateJSONSchema(item, schema: itemSchema, path: "\(path)[\(i)]")
                }
            }
        case "string":
            #expect(value.stringValue != nil, "\(path): expected string, got \(value)")
        default:
            break
        }
    }
}
