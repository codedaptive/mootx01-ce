import Foundation
import AriaMCP
import OSLog

extension DaemonProvider {

    /// Orderly shutdown: remove only this provider's own descriptor
    /// (instance + generation match), then release the lock.
    public func shutdown() async throws -> DescriptorRemovalOutcome {
        guard let handle = lockHandle, let layout, let current = activation else {
            throw DaemonProviderError.lockUnavailable
        }
        let outcome = try DescriptorPublisher(descriptorFile: layout.descriptorFile)
            .removeOwnDescriptor(
                instanceIdentifier: current.descriptor.instanceIdentifier,
                descriptorGeneration: current.descriptor.descriptorGeneration
            )
        handle.release()
        lockHandle = nil
        activation = nil
        installationRoot = nil
        self.layout = nil
        ProviderLog.logger.info(
            "provider shut down; descriptor=\(outcome.rawValue, privacy: .public)"
        )
        return outcome
    }
}
