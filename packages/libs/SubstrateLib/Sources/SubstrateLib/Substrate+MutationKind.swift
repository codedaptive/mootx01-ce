// Substrate+MutationKind.swift
//
// The mutation kinds `Substrate.mutate` takes (cookbook § 10.3).

extension Substrate {
    public enum MutationKind: String {
        case confirm, reject, contest, supersede
        case automatedConfirm = "automated_confirm"
        case decay, expire
        case lineageAdvance = "lineage_advance"
        case actuatorConfirm = "actuator_confirm"
    }
}
