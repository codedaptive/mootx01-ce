/// The classified call type for a tools/call, matched against a verbMap. Two
/// verbs are recognized; everything else is unclassifiable (primary-only).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BridgeCallType {
    Write,
    Query,
}
