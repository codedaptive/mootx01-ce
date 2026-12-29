import ServingLib

func foregroundTicketDue(method: String, params: JSONValue?) -> Bool {
    guard method == "tools/call" else { return false }
    guard case .object(let fields)? = params, case .string(let name)? = fields["name"] else { return true }
    return name != "moot_dream" && name != "moot_reindex"
}
