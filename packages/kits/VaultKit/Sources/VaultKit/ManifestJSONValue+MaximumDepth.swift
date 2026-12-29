extension ManifestJSONValue {
    /// The deepest nesting `parse` accepts: arrays and objects nested more than this
    /// many levels, the root counted, are refused. The parser and everything that walks
    /// a value (`canonicalJSON`, `==`, deinit) recurse once per level, so an unbounded
    /// depth can overflow a thread's stack. 127 is also the deepest serde_json
    /// accepts with its default recursion limit of 128, chosen to match the Rust port.
    static let maximumDepth = 127
}
