/// Content kind for `lookup(_:contentKind:)`. `.code`
/// anchors nonempty input at FDC `005`.
public enum EideticContentKind: Equatable, Sendable {
    case text
    case code
}
