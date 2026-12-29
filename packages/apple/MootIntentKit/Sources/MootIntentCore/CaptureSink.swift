import Foundation
import ServingLib

// MARK: - CaptureSink  (Share Sheet submit-in)
//
// Files one shared item (text, a URL, or a selection from almost any app)
// as a verbatim drawer. Shared by every host capture surface and by the
// host-side drain of the Share-Sheet handoff.
//
// The share extension never calls this: it runs in its own process and must
// not open the estate. It enqueues into ShareInboxSpool; the host's drain
// empties the spool through this sink.

public struct CaptureSink: Sendable {

    public init() {}

    /// A normalized piece of shared content. A Share Extension maps the
    /// system's NSItemProvider payloads onto this, so the host's capture path
    /// stays free of UIKit/AppKit share types. Codable because the extension
    /// hands items to the host through the ShareInboxSpool (one file per item
    /// in the app-group container); the extension process never opens the estate.
    public struct SharedItem: Sendable, Codable {
        public let text: String
        /// Subject-matter location the drawer is filed under. Defaults to
        /// `shared` so captures land somewhere predictable.
        public let location: String
        /// The one-sentence assertion `moot_file_memory` requires, when the
        /// sharing surface knows one. A shared web page's title or a mail
        /// message's subject line beats anything derivable from the body.
        /// `nil` means "derive it" (see `capture`).
        ///
        /// Optional so a spooled item written without this key still decodes:
        /// a synthesised `Codable` reads a missing Optional key as `nil`, and
        /// that item takes the derived-subject path. Keep it Optional for this reason.
        public let subject: String?

        public init(text: String, location: String = "shared", subject: String? = nil) {
            self.text = text
            self.location = location
            self.subject = subject
        }
    }

    /// File one shared item as a verbatim drawer via the ARIA tool surface.
    /// Returns the human-readable result text (the filed-memory confirmation).
    /// Throws `IntentToolError.substrateRefused` when the substrate declines the
    /// filing, `IntentToolError.transportFailed` when no answer arrives (the
    /// drawer may or may not have been filed, so the caller must not assume
    /// either), and `IntentToolError.notSent` when the call never left the app,
    /// so nothing was filed.
    public func capture(_ item: SharedItem, using caller: any MootToolCalling) async throws -> String {
        // `subject` is required by the tool: it is the assertion the dense
        // recall row renders, so a capture without one is refused outright.
        //
        // `CaptureSubject.resolve` chooses the subject. A supplied subject is
        // used after whitespace normalization. Without one (absent, empty, or
        // whitespace-only), the subject is derived from the body's leading
        // sentence, which states what the content opens with rather than what
        // it claims.
        let subject = CaptureSubject.resolve(supplied: item.subject, body: item.text)
        let result = await caller.callTool("moot_file_memory", arguments: [
            "content": .string(item.text),
            "subject": .string(subject),
            "location": .string(item.location),
        ])
        try result.throwIfFailed()
        return result.text
    }
}
