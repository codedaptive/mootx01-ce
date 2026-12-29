import Foundation
import MootProductIdentity
import OSLog
import GeniusLocusKit
import LocusKit

/// The public surface a control layer (ARIA_MCP) calls to bridge a MOOT
/// estate and a Markdown vault in both directions.
///
/// `VaultBridge` is a thin facade: `ObsidianAdapter` (or any `VaultAdapter`)
/// handles file ⇄ `NoteIR`, and `DrawerMapping` handles `NoteIR` ⇄ substrate.
/// The bridge fuses the two into one projection per MOOT. Calls are `async throws`.
/// The enqueue, drift detection, and watched-source scheduler live elsewhere.
public struct VaultBridge: Sendable {

    let kit: GeniusLocusKit
    let adapter: VaultAdapter
    let mapping: DrawerMapping

    static let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "VaultKit")

    /// - Parameters:
    ///   - kit: the opened `GeniusLocusKit` instance whose estates this
    ///     bridge reads and writes.
    ///   - adapter: the vault format adapter. Defaults to Obsidian.
    ///   - mapping: the substrate mapping policy (actor id, embedding-model
    ///     id, FDC feature flag). Defaults are import-safe.
    public init(
        kit: GeniusLocusKit,
        adapter: VaultAdapter = ObsidianAdapter(),
        mapping: DrawerMapping = DrawerMapping()
    ) {
        self.kit = kit
        self.adapter = adapter
        self.mapping = mapping
    }
}
