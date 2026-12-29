import SubstrateTypes

extension GeniusLocusKit {
    /// Whether `handle` is still in the registry and still the open whose
    /// span generation was read as `generation` (`isSameOpen`). False once a
    /// close has dropped the registry entry, and after a close and reopen.
    /// Code that awaits and then writes actor state (caches, census, marks,
    /// queue and clock) or store rows checks it after the await and before
    /// each such write; each picks its own reaction to a false answer.
    func isStillOpen(_ handle: EstateHandle, since generation: UInt64?) -> Bool {
        registry[handle] != nil && isSameOpen(handle, generation)
    }
}
