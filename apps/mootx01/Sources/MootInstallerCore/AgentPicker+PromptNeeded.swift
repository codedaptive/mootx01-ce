extension AgentPicker {
    static func promptNeeded(purpose: Purpose, preChecked: Set<String>, yes: Bool, interactive: Bool) -> Bool {
        if yes || !interactive {
            return false
        }
        return !(purpose == .uninstall && preChecked.isEmpty)
    }
}
