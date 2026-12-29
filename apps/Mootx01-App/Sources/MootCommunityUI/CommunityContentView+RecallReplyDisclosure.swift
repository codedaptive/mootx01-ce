import SwiftUI

extension CommunityContentView {
    /// The verbatim wire reply, demoted to an explicitly labeled, copyable
    /// disclosure — never the pane's primary content (R-C6).
    func recallReplyDisclosure(_ reply: String) -> some View {
        Section {
            DisclosureGroup(String(localized: "recall.reply.title")) {
                Text(reply)
                    .font(.caption.monospaced())
                    .textSelection(.enabled)
                    .frame(maxWidth: .infinity, alignment: .leading)
            }
        }
    }
}
