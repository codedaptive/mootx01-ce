/// The classified call type for a tools/call, matched against a backend's
/// verbMap. The bridge recognizes two verbs; everything else is unclassifiable and
/// is served from the primary verbatim without any secondary fan-out.
enum BridgeCallType: Equatable {
    case write
    case query
}
