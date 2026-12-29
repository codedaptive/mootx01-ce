import AriaMCPWire
import Foundation
import MootCommunityGateway

// MARK: - Community recall presentation (census com.recall.result R-C6,
// com.recall.empty R-C7)
//
// The Recall pane's human rendering of a `moot_memory_search` reply. The
// reply's `structuredContent` block — {id, subject?, firstSentence?,
// content?, room?, eventTime} per row, declared by the tool's outputSchema —
// is the one truthful source of per-record data: the display text
// interpolates caller-authored drawer content, so it is never parsed for
// structure here (the same forgery argument the review builders rely on: they
// read the v2 structured envelope, never the summary text). The verbatim reply is preserved in every outcome for the labeled
// secondary disclosure; it is never the primary rendering.
//
// Decoding fails CLOSED: a reply whose structured block is missing, has the
// wrong shape, or contains a row without an id is presented as
// `.unstructured` — the honestly labeled verbatim reply — never as a
// partially decoded list. Silently dropping rows would misstate how many
// records matched.

/// Decodes a `moot_memory_search` call record into the pane's outcome.
enum CommunityRecallPresentation {

    /// The human outcome for one completed recall call.
    static func outcome(of call: GatewayCall) -> CommunityRecallOutcome {
        if call.isError {
            return .failed(reply: call.text)
        }
        guard let rows = call.structured?.objectValue?["results"]?.arrayValue else {
            return .unstructured(reply: call.text)
        }
        var items: [CommunityRecallResult] = []
        for row in rows {
            // A row without an object shape or an id fails the WHOLE decode
            // closed: presenting the remaining rows would misstate the match
            // count, so the labeled verbatim reply stands in instead.
            guard let object = row.objectValue,
                  let id = object["id"]?.stringValue else {
                return .unstructured(reply: call.text)
            }
            items.append(CommunityRecallResult(
                id: id,
                subject: object["subject"]?.stringValue,
                firstSentence: object["firstSentence"]?.stringValue,
                content: object["content"]?.stringValue,
                room: object["room"]?.stringValue,
                recordedAt: object["eventTime"]?.stringValue
                    .flatMap { ISO8601DateFormatter().date(from: $0) }
            ))
        }
        return items.isEmpty ? .empty(reply: call.text)
                             : .results(items, reply: call.text)
    }
}
