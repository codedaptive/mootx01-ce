import Foundation

/// One navigation entry in the sidebar, with a stable ID that never changes
/// across locale or model re-instantiation.
///
/// IDs use a dotted-namespace convention: "workspace.<feature>".
/// They are literal string constants — NOT derived from display labels —
/// so locale or L10n changes cannot reorder or alias entries.
public struct WorkspaceSection: Identifiable, Sendable {
    /// Stable identifier; used as the sidebar selection value and as the
    /// accessibility identifier for the row.
    public let id: String
    /// Localization key resolved to display text by the view layer.
    public let label: String
    /// SF Symbols name for the sidebar icon.
    public let systemImage: String
}
