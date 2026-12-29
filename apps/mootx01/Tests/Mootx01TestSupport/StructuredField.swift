import AriaMCP
import ServingLib

/// Extract a string field from a tool result's structuredContent.
public func structuredField(_ result: JSONValue, _ key: String) -> String? {
    guard case .object(let obj) = result,
          case .object(let sc) = obj["structuredContent"],
          case .string(let v) = sc[key] else { return nil }
    return v
}
