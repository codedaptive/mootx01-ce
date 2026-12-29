/// Which layout produced a lock: the production provider directory, or a
/// proof context nested beneath it. Carried by every lock handle and proof so
/// downstream licenses (the K_install mint above all) can be
/// bound to WHERE the serialization actually lives — a proof-directory lock
/// must never license an act against the production credential.
public enum ProviderLayoutContext: String, Sendable, Equatable {
    /// The production provider directory.
    case production
    /// A proof context (or any acquisition that did not positively claim the
    /// production layout — the fail-closed default).
    case proof
}
