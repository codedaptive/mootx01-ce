import AriaMCPWire
import ServingLib

/// A tool-call arguments object whose values are all strings.
package func vaultArgs(_ pairs: [String: String]) -> JSONValue {
    .object(pairs.mapValues { JSONValue.string($0) })
}
