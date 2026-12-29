extension MootProductIdentity.Settings {
    static func settingNestedValues(_ values: [(path: [String], value: String)], in root: [String: Any]) throws -> [String: Any] {
        try values.reduce(root) { merged, pair in
            guard pair.path.count >= 2 else { throw WriteError("config.json key path must name a section and a key") }
            return try setting(pair.value, at: pair.path, depth: 0, in: merged)
        }
    }

    private static func setting(_ value: String, at path: [String], depth: Int, in object: [String: Any]) throws -> [String: Any] {
        var result = object
        guard depth < path.count - 1 else {
            result[path[depth]] = value
            return result
        }
        let child: [String: Any]
        switch object[path[depth]] {
        case .none: child = [:]
        case .some(let nested as [String: Any]): child = nested
        case .some: throw WriteError("config.json \(path[...depth].joined(separator: ".")) is not a JSON object")
        }
        result[path[depth]] = try setting(value, at: path, depth: depth + 1, in: child)
        return result
    }
}
