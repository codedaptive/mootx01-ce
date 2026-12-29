import AriaMCPWire
import ServingLib

/// The success reply of `moot_dream`.
///
/// `server` is the completed cycle's receipt as wire data: the counts, `proposalsEmitted`,
/// `dreamedTunnelPairs` and the optional association counts. Every value is the server's, so
/// data is the receipt itself. Only a completed cycle carries a receipt; the other statuses
/// reply as refusals, so the success text is fixed.
enum AriaV2DreamConfirmation {
    static func render(arguments: JSONValue, server: JSONValue) -> AriaV2WriteConfirmation {
        AriaV2WriteConfirmation(data: server, text: "Dreaming cycle completed.")
    }
}
