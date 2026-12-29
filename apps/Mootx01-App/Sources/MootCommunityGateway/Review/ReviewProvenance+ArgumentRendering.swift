import Foundation
import AriaMCPWire
import ServingLib

// MARK: - Argument rendering

extension ReviewProvenance {
    /// Stringify tool arguments for the audit record. `JSONValue` is not
    /// `Codable`-stable for provenance display, and provenance must survive a
    /// JSON round-trip for the moot-mgr lineage pane, so values are rendered to
    /// text once at capture time. Scalars render bare — the audit record reads as
    /// `wing: Agentic Memory` and `topK: 5`, not `wing: "Agentic Memory"` and
    /// `topK: integer(5)`. Doubles use `String(_:)` (f64 shortest round-trip).
    static func renderArguments(_ arguments: [String: JSONValue]) -> [String: String] {
        arguments.reduce(into: [:]) { out, pair in
            switch pair.value {
            case .string(let value): out[pair.key] = value
            case .integer(let value): out[pair.key] = String(value)
            case .double(let value): out[pair.key] = String(value)
            case .bool(let value): out[pair.key] = String(value)
            case .null: out[pair.key] = "null"
            // Arrays and objects have no bare rendering; no builder passes one
            // today, and a structural dump is still a faithful audit record.
            case .array, .object: out[pair.key] = String(describing: pair.value)
            }
        }
    }
}
