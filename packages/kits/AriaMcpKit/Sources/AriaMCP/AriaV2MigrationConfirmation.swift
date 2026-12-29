import AriaMCPWire
import ServingLib

/// The success replies of the two migration writes, under R-370. The texts name
/// no estate: the estate is launch context, not a value the call chose. The
/// migration reads (`moot_synthesize`, `moot_federated_recall`) keep
/// `AriaV2Orchestration.response`'s text.
///
/// `server` is the lower's receipt as `AriaV2Orchestration` serializes it.
enum AriaV2MigrationConfirmation {
    /// `{status, discard_outcomes}`: the server's per-branch outcomes, each
    /// `branch_id` kept as the join key; the promoted and discarded id lists
    /// repeat what the call sent and go.
    static func confirm(arguments: JSONValue, server: JSONValue) -> AriaV2WriteConfirmation {
        let receipt = server.objectValue ?? [:]
        return .init(
            data: .object(receipt.filter { ["status", "discard_outcomes"].contains($0.key) }),
            text: "moot_migration_confirm completed.")
    }

    /// The computed benchmark (reports, rankings, disqualified and the winner's
    /// minted branch id) without `winner_plan_name`, a plan name the call sent.
    static func run(arguments: JSONValue, server: JSONValue) -> AriaV2WriteConfirmation {
        let receipt = server.objectValue ?? [:]
        return .init(
            data: .object(receipt.filter { $0.key != "winner_plan_name" }),
            text: "moot_migration_run completed.")
    }
}
