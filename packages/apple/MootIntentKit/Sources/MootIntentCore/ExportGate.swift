import ServingLib

// MARK: - ExportGate
//
// The one definition of the export gate: the recall filter that limits a
// result to drawers their owner marked exportable. Two surfaces apply it, and
// both call `scoped(_:)`, so the filter has a single spelling:
//
// - MootURLRouter, for every recall that arrives over x-callback-url. No caller
//   identity can be vouched for on that path.
// - recallDrawers(publicOnly: true) in MootToolCalling, for every public-only
//   drawer lookup. The gate covers the search arguments and the list arguments
//   alike: a blank query enumerates the default wing through `moot_memory_list`,
//   and that list reads the same filter value.
//
// The gate is applied after a request's own arguments are read, so it wins
// over any `filter` the request carries. A request cannot widen a public
// surface by naming a different filter.

/// The export gate for recall arguments on public surfaces.
public enum ExportGate {

    /// The filter value that `moot_memory_search` and `moot_memory_list` both read
    /// as "exportable drawers only".
    private static let exportableFilter = "exportable"

    /// Returns `arguments` with `filter` set to `"exportable"`. A `filter`
    /// already present is replaced, never kept: the gate is fixed here, not by
    /// the request. Every other argument is returned unchanged.
    public static func scoped(_ arguments: [String: JSONValue]) -> [String: JSONValue] {
        var gated = arguments
        gated["filter"] = .string(exportableFilter)
        return gated
    }
}
