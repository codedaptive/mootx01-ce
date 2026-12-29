/// A handle to one configured backend: its live transport, its name, and its
/// verbMap. Bundled so the bridge can swap "primary" by swapping which handle is
/// designated primary, without re-deriving anything.
struct BridgeBackend: Sendable {
    let transport: RawMCPBackend
    let name: String
    let verbMap: VerbMap
}
