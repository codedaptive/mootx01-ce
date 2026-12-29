import LocusKit

extension JsonSeedFile {
    private static let tunnelKeys: Set<String> =
        ["from", "to", "kind", "label"]

    /// Tunnel kind labels — the full closed `TunnelKind` vocabulary, spelled
    /// as the Swift case names (the canonical spelling in schema v1).
    private static let tunnelKindLabels: [String: TunnelKind] = [
        "supersedes": .supersedes, "references": .references,
        "blocks": .blocks, "validates": .validates,
        "contradicts": .contradicts, "derivesFrom": .derivesFrom,
        "covers": .covers, "elaborates": .elaborates,
        "respondsTo": .respondsTo, "parent": .parent,
    ]
    private static let tunnelKindVocabulary =
        "supersedes, references, blocks, validates, contradicts, "
        + "derivesFrom, covers, elaborates, respondsTo, parent"

    static func parseTunnel(
        _ element: Any, index: Int, recordIDs: Set<String>
    ) throws -> JsonSeedTunnel {
        guard let object = element as? [String: Any] else {
            throw err("tunnel[\(index)]: must be a JSON object")
        }
        let at = "tunnel[\(index)]"
        if let unknown = object.keys.filter({ !tunnelKeys.contains($0) }).sorted().first {
            throw err("\(at): unknown key \"\(unknown)\" — schema v1 tunnel keys are from, to, kind, label")
        }
        guard let from = object["from"] as? String, !from.isEmpty else {
            throw err("\(at): from is missing or empty")
        }
        guard recordIDs.contains(from) else {
            throw err("\(at): from \"\(from)\" does not resolve to a record id in this file")
        }
        guard let to = object["to"] as? String, !to.isEmpty else {
            throw err("\(at): to is missing or empty")
        }
        guard recordIDs.contains(to) else {
            throw err("\(at): to \"\(to)\" does not resolve to a record id in this file")
        }
        guard let kindLabel = object["kind"] as? String, let kind = tunnelKindLabels[kindLabel] else {
            throw err("\(at): unknown kind \"\(stringOrType(object["kind"]))\" (valid: \(tunnelKindVocabulary))")
        }
        var label: String?
        if object.keys.contains("label") {
            guard let labelValue = object["label"] as? String, !labelValue.isEmpty else {
                throw err("\(at): label is empty (omit it to use the generated default)")
            }
            label = labelValue
        }
        return JsonSeedTunnel(from: from, to: to, kind: kind, label: label)
    }
}
