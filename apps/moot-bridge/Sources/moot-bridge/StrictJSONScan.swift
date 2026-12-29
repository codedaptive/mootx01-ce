/// The strict reader that `BridgeServer.classifyFrame` runs on every client frame. `check`
/// refuses every document serde_json refuses; serde_json is the reference parser for the
/// Rust port. `decode` builds the value of a frame that passes `check`.
///
/// Foundation accepts several forms serde_json refuses: a trailing comma, a leading
/// zero, a lone surrogate escape, and a number beyond the Double range. Each is refused
/// by `check`, before any value is built. A repeated object key keeps its last value, as
/// serde_json does. `JSONDecoder` keeps the first, so client frames are not decoded by it.
enum StrictJSONScan {
    /// The deepest container nesting accepted, counting the outer frame object.
    ///
    /// serde_json starts its `remaining_depth` at 128 and takes one per open container,
    /// refusing when the count reaches zero. The 128th nested container is therefore
    /// refused, and 127 is the deepest that parses. The frame-rejection tests pin this
    /// boundary.
    static let maxNesting = 127
}
