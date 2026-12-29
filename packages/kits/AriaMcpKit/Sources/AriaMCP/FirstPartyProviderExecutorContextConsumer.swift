// FirstPartyProviderExecutorContextConsumer.swift

/// Optional provider capability for an estate-backed executor.  The
/// concrete provider owns the executor and its durable session/ledger state;
/// Community injects only a resolver for the daemon's current estate.
/// `FirstPartyInProcessProvider` injects a resolver that always returns the
/// session its owner passed in.
public protocol FirstPartyProviderExecutorContextConsumer: FirstPartyProvider {
    func installFirstPartyProviderExecutorContext(
        _ context: any FirstPartyProviderExecutorContext
    ) async
}
