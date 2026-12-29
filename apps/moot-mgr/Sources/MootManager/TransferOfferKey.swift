// TransferOfferKey.swift
//
// The kinds of id `TransferOffers` holds: each is offered by one read (a job
// also by a write) and taken by the transfer routes that act on it.

/// Which ids an offer is: an import plan's token, the export scopes' tokens, an
/// export plan's token, or a transfer job's id.
enum TransferOfferKey: Hashable, Sendable {
    case importPlan, exportScopes, exportPlan, job
}
