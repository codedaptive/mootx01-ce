import SubstrateKernel

// Resolved once, on first use (a module-level global initializes lazily on
// first access), and shared by the static API and every Session. The kernel
// is stateless and Sendable, so one instance serves all callers without
// per-call platform selection. Internal and not @usableFromInline: only
// EngramLib.kernel() and Session.init read it, and neither is inlinable.
internal let _engramLibCachedKernel: any SubstrateKernel = PortableKernel.kernelForCurrentPlatform()
