/// The test-only write-mirror seam interleaves a single-row write after its
/// table commit or inside its float-index mirror (SPEC B-13h), or a deletion
/// before it tombstones resident slots. Internal; tests reach it through
/// `@testable import`.
enum WriteMirrorSite: Equatable, Sendable {
    /// After the table commit, before the mirror starts.
    case committed
    /// Inside the float-index mirror, between `removePosition` and `add`.
    case floatApply
    /// Before a deletion tombstones the resident array, while its mutation turn is held.
    case binaryApply
}
