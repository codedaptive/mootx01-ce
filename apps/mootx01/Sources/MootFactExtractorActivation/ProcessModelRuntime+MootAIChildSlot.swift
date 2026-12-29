#if os(macOS) && canImport(CoreAI)
import CorpusKitProviders
import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import LatticeLibProviders
import ModelRuntimeKit
import ModelRuntimeKitProviders
import MootProductIdentity

extension ProcessModelRuntime {
    /// The one `mootai` child of a process, installed once
    /// (`installMootAIChild`): the first successful install wins, so every
    /// later activation shares it. Nil until one succeeds.
    package final class MootAIChildSlot: @unchecked Sendable {
        private let lock = NSLock()
        private var installed: MootAIChild?
        private var reportedUnavailable = false

        /// An empty slot.
        package init() {}

        /// The installed child, nil when none is.
        package var child: MootAIChild? { lock.withLock { installed } }

        /// The installed child, or the child `make` builds when none is
        /// installed yet, which is then installed. A `make` that throws
        /// installs nothing; `unavailable` receives the first such error of
        /// the slot's life only, so the reason is reported once.
        func install(_ make: () throws -> MootAIChild,
                     unavailable: (any Error) -> Void) -> MootAIChild? {
            lock.withLock {
                if let installed { return installed }
                do {
                    let made = try make()
                    installed = made
                    return made
                } catch {
                    if !reportedUnavailable {
                        reportedUnavailable = true
                        unavailable(error)
                    }
                    return nil
                }
            }
        }
    }
}
#endif
