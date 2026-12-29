public func isFirstPartyTarget(_ target: String, profile: ServingProfile) -> Bool {
    let base = profile.requestPath
    if target == base { return true }
    return target.hasPrefix(base + "/") || target.hasPrefix(base + "?")
}
