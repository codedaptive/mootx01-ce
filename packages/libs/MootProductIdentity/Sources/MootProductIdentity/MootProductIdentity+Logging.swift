// MootProductIdentity+Logging.swift — the OSLog subsystem and category names.

extension MootProductIdentity {

    // MARK: Logging

    /// OSLog coordinates. One subsystem for the whole product, so one Console
    /// filter shows every kit, daemon and app surface; the category names the
    /// module, with an optional topic for a surface an operator filters on
    /// separately (sync engines, key custody, migrations).
    public enum Logging {
        /// `com.mootx01.kit`: the subsystem every `Logger` in the product uses.
        public static let subsystem = product("kit")

        /// `Module` or `Module.Topic`. The module is the Swift target's name;
        /// the topic, when given, is a CamelCase word for the surface.
        public static func category(_ module: String, topic: String? = nil) -> String {
            guard let topic, !topic.isEmpty else { return module }
            return "\(module).\(topic)"
        }
    }
}
