/// The pinned refusal text for a directory at `path`. The path is interpolated as given, with no
/// escaping, the same convention the R-93 refusal uses.
public func pinnedRefusal(for path: String) -> String {
    "refusing to migrate: \(path) is a directory, not a leftover encryption copy. "
        + "MOOTx01 never deletes a directory there. Nothing was changed. Move it aside, then start again."
}
