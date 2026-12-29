extension EstateCatalog {

    static func appendLexically(_ base: [String], _ rest: ArraySlice<String>) -> [String] {
        var kept = base
        for component in rest {
            switch component {
            case ".": continue
            case "..": if !kept.isEmpty { kept.removeLast() }
            default: kept.append(component)
            }
        }
        return kept
    }
}
