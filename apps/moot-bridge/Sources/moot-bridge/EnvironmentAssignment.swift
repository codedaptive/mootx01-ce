/// One `NAME=VALUE` environment assignment from the leading tokens of a backend command.
struct EnvironmentAssignment: Equatable, Sendable {
    let name: String
    let value: String
}
