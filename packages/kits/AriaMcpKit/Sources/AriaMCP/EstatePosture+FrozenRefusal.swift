// EstatePosture+FrozenRefusal.swift — the one frozen gate by tool name.

extension EstatePosture {
    /// The refusal a frozen serve returns for `tool`, or nil when the call may
    /// run. Both the public dispatcher (`ToolDispatcher.dispatchV2`) and the
    /// first-party provider (`FirstPartyProviderExecutor`) gate through it, so
    /// every lane refuses the same set. It reads the mutation inventory
    /// (`ToolMutationInventory.frozenRefusedTools`), never an operation's typed
    /// effect.
    func frozenRefusal(tool: String) -> AriaV2OperationalRefusal? {
        guard self == .frozen, ToolMutationInventory.frozenRefusedTools.contains(tool) else { return nil }
        return AriaV2OperationalRefusal(
            code: "estate_frozen",
            message: EstatePosture.refusalMessage(tool: tool),
            retryable: false
        )
    }
}
