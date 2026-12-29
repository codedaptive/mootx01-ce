import AriaMCP
import ServingLib

/// Extract the structuredContent object from an MCP result.
public func extractSC(_ result: JSONValue) -> [String: JSONValue]? {
    guard case .object(let outer) = result,
          case .object(let sc) = outer["structuredContent"]
    else { return nil }
    return sc
}
