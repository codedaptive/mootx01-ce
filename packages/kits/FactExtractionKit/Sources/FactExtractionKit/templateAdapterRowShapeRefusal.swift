func templateAdapterRowShapeRefusal(_ row: TemplateAdapterRow) -> String? {
    if row.pick == .base, let id = row.adapterID {
        return "template adapter table row \(row.template) picks base but names adapter \(id)"
    }
    if row.pick != .base, row.adapterID == nil {
        return "template adapter table row \(row.template) names no adapter"
    }
    return nil
}
