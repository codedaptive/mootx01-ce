// JobKind.swift


/// Whether this registry entry tracks a vault import or a vault export.
enum JobKind: String, Sendable {
    case `import`
    case `export`
}
