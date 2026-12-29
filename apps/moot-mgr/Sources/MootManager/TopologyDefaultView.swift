// TopologyDefaultView.swift: the known topology view ids and the default-view rule.

/// The dashboard's topology views by id, and which one opens by default.
public enum TopologyDefaultView {
    /// The known view ids, in the order the dashboard lists them.
    public static let views: [String] = ["b", "a"]

    /// The view used when none is stored or the stored id is not known.
    public static let fallback = "b"

    /// Whether `id` names a known view (exact match).
    public static func isKnown(_ id: String) -> Bool {
        views.contains(id)
    }

    /// The stored id when it names a known view, else `fallback`.
    public static func resolve(_ stored: String?) -> String {
        guard let stored, isKnown(stored) else { return fallback }
        return stored
    }
}
