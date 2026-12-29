import AriaMCPWire
import Foundation

extension ResultComposer {
    // MARK: - S3 full record (§11.6)

    /// Render the S3 full-record shape.
    /// The `subject:` line is omitted when the drawer carries none.
    /// Tunnels are capped at 50.
    public static func renderS3Record(_ record: FullRecordData) -> ComposedResult {
        var lines: [String] = [
            "memory \(record.id)",
            "room: \(record.room)  wing: \(record.wing)",
        ]
        if let subject = record.subject {
            lines.append("subject: \(subject)")
        }
        lines.append(contentsOf: [
            "filed_at: \(record.filedAt)",
            "event_time: \(record.eventTime)",
            "state: \(record.state)",
            "trust: \(record.trust)",
            "sensitivity: \(record.sensitivity)",
            "exportability: \(record.exportability)",
            "confirmation: \(record.confirmation)",
            "lineage: \(record.lineageID)",
            "tunnels: \(record.tunnels.count)",
        ])
        for tunnel in record.tunnels.prefix(50) {
            let arrow = tunnel.isOutgoing ? "→" : "←"
            lines.append("  \(arrow) \(tunnel.otherID)  [\(tunnel.label)]")
        }
        lines.append("content:")
        lines.append(record.content)
        return ComposedResult(text: lines.joined(separator: "\n"))
    }
}
